use diesel::prelude::*;
use rocket::response::status::Custom;
use shared::response_models::Response;
use rocket::serde::json::Json;
use rocket::http::Status;
use infrastructure::establish_connection;

pub fn delete_service_request(id: i32) -> Custom<Json<Response>> {
    use infrastructure::schema::service_requests::dsl::*;
    let conn = &mut establish_connection();

    match diesel::delete(service_requests.filter(_id.eq(id))).execute(conn) {
        Ok(0) => {
            let response = Response {
                message: "Service request not found".to_string(),
                payload: None,
            };
            Custom(Status::NotFound, Json(response))
        }
        Ok(_) => {
            let response = Response {
                message: "Service request deleted successfully".to_string(),
                payload: None,
            };
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error deleting service request: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
