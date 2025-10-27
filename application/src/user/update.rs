use rocket::serde::json::Json;
use shared::{response_models::{ Response, ResponseValue }, utils};
use rocket::response::status::Custom;
use domain::models::*;
use rocket::http::Status;
use infrastructure::{ establish_connection, schema::permissions };
use diesel::prelude::*;

pub fn update_user(id: i32, user: Json<UpdateUser>) -> Custom<Json<Response>> {
    use infrastructure::schema::users::dsl::*;
    let conn = &mut establish_connection();
    let mut user = user.into_inner();
    if user.password_hash.is_some(){
        user.password_hash =Some(utils::encrypt_password(&user.password_hash.unwrap()));
    }
    match
        diesel
            ::update(users.filter(user_id.eq(id)))
            .set(&user)
            .get_result::<User>(conn)
    {
        Ok(update_user) => {
            let response = Response {
                message: "User updated successfully".to_string(),
                payload: Some(ResponseValue::User(update_user)),
            };
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error updating user: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}

pub fn update_client(id: i32, client: Json<UpdateClient>) -> Custom<Json<Response>> {
    use infrastructure::schema::clients::dsl::*;
    let conn = &mut establish_connection();
    let client = client.into_inner();
    match
        diesel
            ::update(clients.filter(client_id.eq(id)))
            .set(&client)
            .get_result::<Client>(conn)
    {
        Ok(update_client) => {
            let response = Response {
                message: "Client updated successfully".to_string(),
                payload: Some(ResponseValue::Client(update_client)),
            };
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error updating client: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
pub fn update_role(id: i32, role: Json<UpdateRole>) -> Custom<Json<Response>> {
    use infrastructure::schema::roles::dsl::*;
    let conn = &mut establish_connection();
    let role = role.into_inner();
    match
        diesel
            ::update(roles.filter(role_id.eq(id)))
            .set(&role)
            .get_result::<Role>(conn)
    {
        Ok(update_role) => {
            let response = Response {
                message: "Role updated successfully".to_string(),
                payload: Some(ResponseValue::Role(update_role)),
            };
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error updating role: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
pub fn update_role_permission(
    id: i32,
    role_id: i32,
    permission: Json<UpdatePermission>
) -> Custom<Json<Response>> {
    use infrastructure::schema::permissions::dsl::*;
    let conn = &mut establish_connection();
    let permission = permission.into_inner();
    match
        diesel
            ::update(permissions.filter(_id.eq(id).and(role_id.eq(role_id))))
            .set(&permission)
            .get_result::<Permission>(conn)
    {
        Ok(update_permission) => {
            let response = Response {
                message: "Permission updated successfully".to_string(),
                payload: Some(ResponseValue::Permission(update_permission)),
            };
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error updating permission: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
pub fn update_password_with_otp(
    user_email: String,
    new_password: String
) -> Custom<Json<Response>> {
    use infrastructure::schema::users::dsl::*;
    let connection = &mut establish_connection();
    match
        diesel
            ::update(users.filter(email.eq(&user_email)))
            .set(password_hash.eq(&new_password))
            .execute(connection)
    {
        Ok(_) => {
            let response = Response {
                message: "Password updated successfully".to_string(),
                payload: None,
            };
            Custom(Status::Ok, Json(response))
        }
        Err(err) => {
            let error_message = format!("Database error - {}", err);
            let response = Response {
                message: error_message,
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}

pub fn update_password_with_username(
    username: String,
    new_password: String
) -> Custom<Json<Response>> {
    use infrastructure::schema::users::dsl::*;
    let connection = &mut establish_connection();
    match
        diesel
            ::update(users.filter(user_name.eq(&username)))
            .set(password_hash.eq(&new_password))
            .execute(connection)
    {
        Ok(_) => {
            let response = Response {
                message: "Password updated successfully".to_string(),
                payload: None,
            };
            Custom(Status::Ok, Json(response))
        }
        Err(err) => {
            let error_message = format!("Database error - {}", err);
            let response = Response {
                message: error_message,
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
