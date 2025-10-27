use domain::models::*;
use infrastructure::establish_connection;
use diesel::prelude::*;
use rocket::response::status::Custom;
use shared::response_models::{ Response, ResponseValue };
use rocket::serde::json::Json;
use rocket::http::Status;

pub fn update_service_request(
    id: i32,
    service_request: Json<UpdateServiceRequest>
) -> Custom<Json<Response>> {
    use infrastructure::schema::service_requests::dsl::*;
    let conn = &mut establish_connection();
    let service_request = service_request.into_inner();

    match
        diesel
            ::update(service_requests.filter(_id.eq(id)))
            .set(&service_request)
            .returning(ServiceRequest::as_returning())
            .get_result::<ServiceRequest>(conn)
    {
        Ok(updated_request) => {
            let response = Response {
                message: "Service request updated successfully".to_string(),
                payload: Some(ResponseValue::ServiceRequest(updated_request)),
            };
            Custom(Status::Ok, Json(response))
        }
        Err(diesel::NotFound) => {
            let response = Response {
                message: "Service request not found".to_string(),
                payload: None,
            };
            Custom(Status::NotFound, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error updating service request: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
