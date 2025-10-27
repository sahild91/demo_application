use rocket::{ get, post, put };
use domain::models::*;
use shared::response_models::{ ResponseValue, Response, ResponseLogin };
use shared::utils;
use rocket::serde::json::Json;
use rocket::response::status::Custom;
use rocket::http::Status;
use shared::request_guard::{ AdminGuard, PermissionGuard };
use shared::utils::check_get_permission;
use application::service::create as service_create;
use application::user::{ read, create, delete, update };

fn get_jwt_payload(user_id: i32, role_id: i32, client_id: i32) -> Result<String, String> {
    match create::create_user_session(user_id) {
        Ok(user_session) => {
            let jwt_playload = JWTPayload {
                role_id: role_id,
                session_token: user_session.session_token.clone(),
                session_id: user_session.session_id.clone(),
                user_id: user_session.user_id.clone(),
                client_id: client_id,
                iat: chrono::Utc::now().timestamp() as usize,
            };
            match utils::encrypt(jwt_playload) {
                Ok(token) => Ok(token),
                Err(e) => Err(e),
            }
        }
        Err(e) => Err(e),
    }
}
fn check_post_permission(permissions: &PermissionGuard, table_name: &str, client_id: i32) -> bool {
    for permission in &permissions.permissions {
        if
            permission.table_name == table_name &&
            permissions.client_id != 1 &&
            permissions.client_id != client_id &&
            permission.is_global
        {
            if !permission.can_insert {
                return false;
            }
        }
    }
    true
}
fn check_put_permission(permissions: &PermissionGuard, table_name: &str, client_id: i32) -> bool {
    for permission in &permissions.permissions {
        if
            permission.table_name == table_name &&
            permissions.client_id != 1 &&
            permissions.client_id != client_id &&
            permission.is_global
        {
            if !permission.can_update {
                return false;
            }
        }
    }
    true
}
fn check_delete_permission(
    permissions: &PermissionGuard,
    table_name: &str,
    client_id: i32
) -> bool {
    for permission in &permissions.permissions {
        if
            permission.table_name == table_name &&
            permissions.client_id != 1 &&
            permissions.client_id != client_id &&
            permission.is_global
        {
            if !permission.can_delete {
                return false;
            }
        }
    }
    true
}

#[post("/", data = "<user>")]
pub async fn create_user(user: Json<NewUser>, _auth: PermissionGuard) -> Custom<Json<Response>> {
    if !check_post_permission(&_auth, "users", user.client_id) {
        let response = Response {
            message: "You do not have permission to insert into users table".to_string(),
            payload: None,
        };
        return Custom(Status::Forbidden, Json(response));
    }

    match create::create_user(user) {
        Ok(new_user) => {
            let response = Response {
                message: "User created successfully".to_string(),
                payload: Some(ResponseValue::User(new_user.clone())),
            };
            tokio::spawn(async move { utils::send_register_email(&new_user) });
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: e,
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}

#[put("/register", data = "<user>")]
pub async fn register_user(user: Json<UpdateUser>) -> Custom<Json<Response>> {
    todo!()
    // match create::create_user(user) {
    //     Ok(new_user) => {
    //         let response = Response {
    //             message: "User created successfully".to_string(),
    //             payload: Some(ResponseValue::User(new_user.clone())),
    //         };
    //         tokio::spawn(async move { utils::send_register_email(&new_user) });
    //         Custom(Status::Ok, Json(response))
    //     }
    //     Err(e) => {
    //         let response = Response {
    //             message: e,
    //             payload: None,
    //         };
    //         Custom(Status::InternalServerError, Json(response))
    //     }
    // }
}

#[post("/auth", data = "<user>")]
pub async fn authenticate_user(user: Json<UserLogin>) -> Custom<Json<ResponseLogin>> {
    let user = user.into_inner();
    match read::get_user_from_login(user) {
        Ok(new_user) => {
            match get_jwt_payload(new_user.user_id, new_user.role_id, new_user.client_id) {
                Ok(token) => {
                    let response = ResponseLogin {
                        message: "User authenticated successfully".to_string(),
                        payload: Some(AuthPayload {
                            user_id: new_user.user_id,
                            role_id: new_user.role_id,
                            JWT: token,
                            mqtt_enabled: new_user.mqtt_enabled,
                        }),
                    };
                    Custom(Status::Ok, Json(response))
                }
                Err(e) =>
                    Custom(Status::Unauthorized, Json(ResponseLogin { message: e, payload: None })),
            }
        }
        Err(e) => Custom(Status::Unauthorized, Json(ResponseLogin { message: e, payload: None })),
    }
}

#[get("/")]
pub async fn get_all_users(_auth: PermissionGuard) -> Custom<Json<Response>> {
    if !check_get_permission(&_auth, "users") {
        let response = Response {
            message: "You do not have permission to read from users table".to_string(),
            payload: None,
        };
        return Custom(Status::Forbidden, Json(response));
    }
    read::get_all_users(_auth.role_id, _auth.client_id)
}

#[get("/<user_id>")]
pub async fn get_user(user_id: i32, _auth: PermissionGuard) -> Custom<Json<Response>> {
    if user_id != _auth.user_id && !check_get_permission(&_auth, "users") {
        let response = Response {
            message: "You do not have permission to read from users table".to_string(),
            payload: None,
        };
        return Custom(Status::Forbidden, Json(response));
    }
    read::get_user_by_id(user_id, _auth.role_id, _auth.client_id)
}

#[post("/auth/reset", data = "<reset>")]
pub fn reset_password(reset: Json<ResetPassword>) -> Custom<Json<Response>> {
    let reset_data = reset.into_inner();
    if reset_data.email.is_none() && reset_data.user_name.is_none() {
        return Custom(
            Status::BadRequest,
            Json(Response {
                message: "Email or username is required".to_string(),
                payload: None,
            })
        );
    }
    if reset_data.email.is_some() {
        create::send_reset_otp(reset_data.email.unwrap())
    } else {
        match read::get_user_by_email(&reset_data.user_name.unwrap()) {
            Ok(user) => {
                let service_request = NewServiceRequest {
                    client_id: user.client_id,
                    user_id: user.user_id,
                    request_type: "reset_password".to_string(),
                    description: Some("Reset password request".to_string()),
                    status: "pending".to_string(),
                };
                service_create::create_service_request(Json(service_request))
            }
            Err(e) =>
                Custom(
                    Status::NotFound,
                    Json(Response {
                        message: e,
                        payload: None,
                    })
                ),
        }
    }
}
#[put("/auth/reset", data = "<reset>")]
pub fn update_password(reset: Json<VerifyOTP>) -> Custom<Json<Response>> {
    match read::verify_otp(reset.clone().into_inner().otp) {
        Ok(user) => {
            let new_password_hash = utils::encrypt_password(&reset.into_inner().new_password);
            if user.user_email.is_none() {
                return Custom(
                    Status::BadRequest,
                    Json(Response {
                        message: "User email is not found contact admin".to_string(),
                        payload: None,
                    })
                );
            } else {
                match delete::delete_otp(user.clone().user_email.unwrap()) {
                    Ok(_) => {
                        update::update_password_with_otp(
                            user.user_email.unwrap(),
                            new_password_hash
                        )
                    }
                    Err(e) => { e }
                }
            }
        }
        Err(e) => e,
    }
}

#[put("/auth/updatepassword", data = "<reset>")]
pub fn change_password(reset: Json<ChangePassword>) -> Custom<Json<Response>> {
    let reset = reset.into_inner();

    match read::get_user_by_email(&reset.user_name) {
        Ok(user) => {
            if utils::verify_password(&reset.old_password, &user.password_hash) {
                let new_password_hash = utils::encrypt_password(&reset.new_password);
                update::update_password_with_username(reset.user_name, new_password_hash)
            } else {
                Custom(
                    Status::Unauthorized,
                    Json(Response {
                        message: "Old password is incorrect".to_string(),
                        payload: None,
                    })
                )
            }
        }
        Err(e) =>
            Custom(
                Status::NotFound,
                Json(Response {
                    message: e,
                    payload: None,
                })
            ),
    }
}

#[put("/<user_id>", data = "<user>")]
pub async fn update_user(
    user_id: i32,
    user: Json<UpdateUser>,
    _auth: AdminGuard
) -> Custom<Json<Response>> {
    update::update_user(user_id, user)
}
