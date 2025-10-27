use rocket::serde::json::Json;
use shared::response_models::Response;
use rocket::response::status::Custom;
use rocket::http::Status;
use infrastructure::establish_connection;
use diesel::prelude::*;

pub fn delete_client(id: i32) -> Custom<Json<Response>> {
    use infrastructure::schema::clients::dsl::*;
    let conn = &mut establish_connection();
    match diesel::delete(clients.filter(client_id.eq(id))).execute(conn) {
        Ok(_) => {
            let response = Response {
                message: "Client deleted successfully".to_string(),
                payload: None,
            };
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error deleting client: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
pub fn delete_role(id: i32) -> Custom<Json<Response>> {
    use infrastructure::schema::roles::dsl::*;
    let conn = &mut establish_connection();
    match diesel::delete(roles.filter(role_id.eq(id))).execute(conn) {
        Ok(_) => {
            let response = Response {
                message: "Role deleted successfully".to_string(),
                payload: None,
            };
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error deleting role: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
pub fn delete_role_permission(id: i32, permission_id: i32) -> Custom<Json<Response>> {
    use infrastructure::schema::permissions::dsl::*;
    let conn = &mut establish_connection();
    match
        diesel
            ::delete(permissions.filter(_id.eq(permission_id)).filter(role_id.eq(id)))
            .execute(conn)
    {
        Ok(_) => {
            let response = Response {
                message: "Role permission deleted successfully".to_string(),
                payload: None,
            };
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error deleting role permission: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
pub fn delete_user(id: i32) -> Custom<Json<Response>> {
    use infrastructure::schema::users::dsl::*;
    let conn = &mut establish_connection();
    match diesel::delete(users.filter(user_id.eq(id))).execute(conn) {
        Ok(_) => {
            let response = Response {
                message: "User deleted successfully".to_string(),
                payload: None,
            };
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error deleting user: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
pub fn delete_user_session(id: i32) -> Custom<Json<Response>> {
    use infrastructure::schema::user_sessions::dsl::*;
    let conn = &mut establish_connection();
    match diesel::delete(user_sessions.filter(session_id.eq(id))).execute(conn) {
        Ok(_) => {
            let response = Response {
                message: "User session deleted successfully".to_string(),
                payload: None,
            };
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error deleting user session: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
pub fn delete_otp(email: String) -> Result<(), Custom<Json<Response>>> {
    use infrastructure::schema::otps::dsl::*;
    let conn = &mut establish_connection();
    match diesel::delete(otps.filter(user_email.eq(email))).execute(conn) {
        Ok(_) => { Ok(()) }
        Err(e) => {
            let response = Response {
                message: format!("Error deleting OTP: {}", e),
                payload: None,
            };
            Err(Custom(Status::InternalServerError, Json(response)))
        }
    }
}
