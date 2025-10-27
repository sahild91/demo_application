use domain::models::*;
use infrastructure::{ establish_connection, schema::permissions };
use diesel::prelude::*;
use rocket::response::status::Custom;
use shared::utils;
use rocket::serde::json::Json;
use diesel::dsl::sql_query;

use shared::response_models::{ Response, ResponseValue };
use rocket::http::Status;
pub fn get_all_clients() -> Custom<Json<Response>> {
    use infrastructure::schema::clients::dsl::*;
    let conn = &mut establish_connection();
    match clients.load::<Client>(conn) {
        Ok(data) => {
            if data.len() == 0 {
                let response = Response {
                    message: "No clients found".to_string(),
                    payload: None,
                };
                return Custom(Status::NotFound, Json(response));
            }
            let response = Response {
                message: "All clients fetched successfully".to_string(),
                payload: Some(ResponseValue::Clients(data)),
            };
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error fetching clients: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
pub fn get_client_by_id(id: i32) -> Custom<Json<Response>> {
    use infrastructure::schema::clients::dsl::*;
    let conn = &mut establish_connection();
    match clients.filter(client_id.eq(id)).load::<Client>(conn) {
        Ok(data) => {
            if data.len() == 0 {
                let response = Response {
                    message: "Client not found".to_string(),
                    payload: None,
                };
                return Custom(Status::NotFound, Json(response));
            }
            let response = Response {
                message: "Client fetched successfully".to_string(),
                payload: Some(ResponseValue::Client(data[0].clone())),
            };
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error fetching client: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
pub fn get_all_roles() -> Custom<Json<Response>> {
    use infrastructure::schema::roles::dsl::*;
    let conn = &mut establish_connection();
    match roles.load::<Role>(conn) {
        Ok(data) => {
            if data.len() == 0 {
                let response = Response {
                    message: "No roles found".to_string(),
                    payload: None,
                };
                return Custom(Status::NotFound, Json(response));
            }
            let response = Response {
                message: "All roles fetched successfully".to_string(),
                payload: Some(ResponseValue::Roles(data)),
            };
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error fetching roles: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}

pub fn get_role_permissions(id: i32) -> Custom<Json<Response>> {
    use infrastructure::schema::roles::dsl::*;
    let conn = &mut establish_connection();
    match permissions::table.filter(permissions::role_id.eq(id)).load::<Permission>(conn) {
        Ok(data) => {
            if data.len() == 0 {
                let response = Response {
                    message: "No permissions found".to_string(),
                    payload: None,
                };
                return Custom(Status::NotFound, Json(response));
            }
            let response = Response {
                message: "All permissions fetched successfully".to_string(),
                payload: Some(ResponseValue::Permissions(data)),
            };
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error fetching permissions: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}

pub fn get_role_by_id(id: i32) -> Custom<Json<Response>> {
    use infrastructure::schema::roles::dsl::*;
    let conn = &mut establish_connection();
    match roles.filter(role_id.eq(id)).load::<Role>(conn) {
        Ok(data) => {
            if data.len() == 0 {
                let response = Response {
                    message: "Role not found".to_string(),
                    payload: None,
                };
                return Custom(Status::NotFound, Json(response));
            }
            let response = Response {
                message: "Role fetched successfully".to_string(),
                payload: Some(ResponseValue::Role(data[0].clone())),
            };
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error fetching role: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
pub fn get_user_from_login(user: UserLogin) -> Result<User, String> {
    use infrastructure::schema::users::dsl::*;
    let conn = &mut establish_connection();
    match users.filter(user_name.eq(&user.user_name)).load::<User>(conn) {
        Ok(user_query) => {
            if user_query.len() == 1 {
                let password_decrypt = utils::decrypt_password(&user_query[0].password_hash);
                match password_decrypt {
                    Ok(password_decrypt) => {
                        if password_decrypt == user.password {
                            return Ok(user_query[0].clone());
                        }
                    }
                    Err(_) => {}
                }
            }
            Err("Error: Invalid user credentials".to_string())
        }
        Err(e) => Err(e.to_string()),
    }
}

pub fn get_user_by_email(email_id: &str) -> Result<User, String> {
    let conn = &mut establish_connection();
    let query = format!("SELECT * FROM users WHERE email_id = {}", email_id);

    match sql_query(query).load::<User>(conn) {
        Ok(data) => {
            if data.len() == 0 {
                return Err("Error: Invalid email address. No records found to update".to_string());
            }
            if data.len() == 1 {
                return Ok(data[0].clone());
            }
            Err("Error: Invalid email address".to_string())
        }
        Err(e) => Err(e.to_string()),
    }
}

pub fn get_all_users(role_id: i32, client_id: i32) -> Custom<Json<Response>> {
    let con = &mut establish_connection();
    let query = if role_id == 1 {
        "SELECT * FROM users".to_string()
    } else {
        format!("SELECT * FROM users WHERE client_id = {} AND role_id = {}", client_id, role_id)
    };
    match sql_query(query).load::<User>(con) {
        Ok(data) => {
            if data.len() == 0 {
                let response = Response {
                    message: "No users found".to_string(),
                    payload: None,
                };
                return Custom(Status::NotFound, Json(response));
            }
            let response = Response {
                message: "All users fetched successfully".to_string(),
                payload: Some(ResponseValue::Users(data)),
            };
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error fetching users: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
pub fn get_user_by_id(user_id: i32, role_id: i32, client_id: i32) -> Custom<Json<Response>> {
    let con = &mut establish_connection();
    let query = if role_id == 1 {
        format!("SELECT * FROM users WHERE user_id = {}", user_id)
    } else {
        format!("SELECT * FROM users WHERE client_id = {} AND user_id = {}", client_id, user_id)
    };
    match sql_query(query).load::<User>(con) {
        Ok(data) => {
            if data.len() == 0 {
                let response = Response {
                    message: "No users found".to_string(),
                    payload: None,
                };
                return Custom(Status::NotFound, Json(response));
            }
            let response = Response {
                message: "User details fetched successfully".to_string(),
                payload: Some(ResponseValue::User(data[0].clone())),
            };
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error fetching users: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
pub fn verify_otp(otp: i32) -> Result<Otp, Custom<Json<Response>>> {
    let connection = &mut establish_connection();
    let query = format!("SELECT * FROM otps WHERE verification_code = {}", otp);
    match sql_query(query).load::<Otp>(connection) {
        Ok(mut otps) => {
            if let Some(otp) = otps.pop() {
                return Ok(otp);
            } else {
                let response = Response {
                    message: "Invalid OTP".to_string(),
                    payload: None,
                };
                return Err(Custom(Status::NotFound, Json(response)));
            }
        }
        Err(err) => {
            let response = Response {
                message: format!("Error verifying OTP: {}", err),
                payload: None,
            };
            return Err(Custom(Status::InternalServerError, Json(response)));
        }
    }
}
pub fn get_user_by_username(username: &str) -> Result<User, String> {
    use infrastructure::schema::users::dsl::*;
    let conn = &mut establish_connection();
    match users.filter(user_name.eq(username)).load::<User>(conn) {
        Ok(user_query) => {
            if user_query.len() == 1 {
                return Ok(user_query[0].clone());
            }
            Err("Error: Invalid username".to_string())
        }
        Err(e) => Err(e.to_string()),
    }
}
