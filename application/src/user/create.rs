use domain::models::*;
use std::any::{ Any, TypeId };
use infrastructure::schema::*;
use rocket::serde::json::Json;
use shared::utils;
use diesel::prelude::*;
use diesel::dsl::sql_query;
use infrastructure::establish_connection;
use rand::distributions::Alphanumeric;
use rand::Rng;
use rocket::response::status::Custom;
use shared::response_models::{ Response, ResponseValue };
use rocket::http::Status;

pub fn create_clients(clients: Json<Vec<NewClient>>) -> Custom<Json<Response>> {
    let conn = &mut establish_connection();
    let clients = clients.into_inner();
    match diesel::insert_into(clients::table).values(&clients).load::<Client>(conn) {
        Ok(clients) => {
            if clients.len() > 0 {
                let response = Response {
                    message: "Clients created successfully".to_string(),
                    payload: Some(ResponseValue::Clients(clients)),
                };
                Custom(Status::Ok, Json(response))
            } else {
                let response = Response {
                    message: "Error creating clients".to_string(),
                    payload: None,
                };
                Custom(Status::InternalServerError, Json(response))
            }
        }
        Err(e) => {
            let response = Response {
                message: format!("Error creating clients: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}

pub fn create_roles(roles: Json<Vec<NewRoleDTO>>, user_id: i32) -> Custom<Json<Response>> {
    let conn = &mut establish_connection();
    let roles = roles.into_inner();
    let mut errors = Vec::new();
    let mut created_roles = Vec::new();

    for role in roles.iter() {
        let new_role = NewRole {
            role_name: role.role_name.clone(),
            created_by: None,
        };
        match diesel::insert_into(roles::table).values(&new_role).load::<Role>(conn) {
            Ok(roles) => {
                if roles.len() > 0 {
                    created_roles.push(roles[0].clone());
                    if let Some(mut permissions) = role.permissions.clone() {
                        for i in permissions.iter_mut() {
                            i.role_id = Some(roles[0].role_id);
                        }
                        let res = create_permissions(Json(permissions));
                        if res.0 == Status::InternalServerError {
                            errors.push(
                                format!("Error creating permissions for role: {}", role.role_name)
                            );
                        }
                    }
                } else {
                    errors.push(format!("Error creating role: {}", role.role_name));
                }
            }
            Err(e) => {
                errors.push(format!("Error creating role: {}: {}", role.role_name, e));
            }
        }
    }

    if errors.is_empty() {
        let response = Response {
            message: "Roles created successfully".to_string(),
            payload: Some(ResponseValue::Roles(created_roles)),
        };
        Custom(Status::Ok, Json(response))
    } else {
        let response = Response {
            message: "Errors occurred while creating roles".to_string(),
            payload: Some(ResponseValue::Errors(errors)),
        };
        Custom(Status::InternalServerError, Json(response))
    }
}

pub fn create_permissions(permissions: Json<Vec<NewPermission>>) -> Custom<Json<Response>> {
    let conn = &mut establish_connection();
    let permissions = permissions.into_inner();
    match diesel::insert_into(permissions::table).values(&permissions).load::<Permission>(conn) {
        Ok(permissions) => {
            if permissions.len() > 0 {
                let response = Response {
                    message: "Permissions created successfully".to_string(),
                    payload: Some(ResponseValue::Permissions(permissions)),
                };
                Custom(Status::Ok, Json(response))
            } else {
                let response = Response {
                    message: "Error creating permissions".to_string(),
                    payload: None,
                };
                Custom(Status::InternalServerError, Json(response))
            }
        }
        Err(e) => {
            let response = Response {
                message: format!("Error creating permissions: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}

pub fn create_user(user: Json<NewUser>) -> Result<User, String> {
    let conn = &mut establish_connection();
    let user = user.into_inner();
    match diesel::insert_into(users::table).values(&user).load::<User>(conn) {
        Ok(users) => {
            if users.len() > 0 {
                Ok(users.into_iter().next().unwrap())
            } else {
                Err("Error: No data inserted".to_string())
            }
        }
        Err(e) => Err(e.to_string()),
    }
}

pub fn create_session(user_session: Json<UserSession>) -> Result<UserSession, String> {
    let conn = &mut establish_connection();
    let user_session = user_session.into_inner();
    let query = format!(
        "INSERT INTO user_sessions (user_id, session_token, exp_time,) VALUES ({}, '{}', '{}')",
        user_session.user_id,
        user_session.session_token,
        user_session.exp_time
    );
    match sql_query(query).load::<UserSession>(conn) {
        Ok(user_sessions) => {
            if user_sessions.len() > 0 {
                Ok(user_sessions.into_iter().next().unwrap())
            } else {
                Err("Error: No data inserted".to_string())
            }
        }
        Err(e) => Err(e.to_string()),
    }
}
pub fn create_user_session(user_id: i32) -> Result<UserSession, String> {
    let conn = &mut establish_connection();
    //generate session token
    let token: String = rand
        ::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(128)
        .map(char::from)
        .collect();
    let query = format!(
        "INSERT INTO user_sessions (user_id, session_token,exp_time) VALUES ({}, '{}','{}') RETURNING *",
        user_id,
        token,
        (chrono::Utc::now() + chrono::Duration::days(365)).naive_utc()
    );
    match sql_query(query).load::<UserSession>(conn) {
        Ok(sessions) => {
            if sessions.len() > 0 {
                Ok(sessions[0].clone())
            } else {
                Err("Error creating session".to_string())
            }
        }
        Err(e) => Err(format!("Error creating session: {}", e)),
    }
}
pub fn send_reset_otp(email: String) -> Custom<Json<Response>> {
    let otp = utils::generate_otp();
    let conn = &mut establish_connection();

    let new_otp = NewOtp {
        user_email: email.clone(),
        verification_code: otp,
        is_password_reset: Some(true),
    };
    match diesel::insert_into(otps::table).values(&new_otp).load::<Otp>(conn) {
        Ok(otp) => {
            if otp.len() > 0 {
                let response = Response {
                    message: "OTP sent successfully".to_string(),
                    payload: None,
                };
                let to_mail = format!("User <{}>", email);
                let subject = "Reset Password OTP";
                let body = format!(
                    "Please use the following OTP to reset your password: {}\n\n\
                If you didn't request a password reset, you can safely ignore this email.\n\n\
                Best regards,\n\
                The Etherwhere Team ",
                    otp[0].verification_code
                );
                tokio::spawn(async move {
                    let _ = utils::mail_sender(&to_mail, subject, &body);
                });
                Custom(Status::Ok, Json(response))
            } else {
                let response = Response {
                    message: "Error sending OTP".to_string(),
                    payload: None,
                };
                Custom(Status::InternalServerError, Json(response))
            }
        }
        Err(e) => {
            let response = Response {
                message: format!("Error sending OTP: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
