use domain::models::*;
use infrastructure::{ establish_connection, schema::service_requests };
use diesel::prelude::*;
use rocket::response::status::Custom;
use shared::response_models::{ Response, ResponseValue };
use rocket::serde::json::Json;
use rocket::http::Status;

pub fn create_service_request(service_request: Json<NewServiceRequest>) -> Custom<Json<Response>> {
    let conn = &mut establish_connection();
    let service_request = service_request.into_inner();

    match
        diesel
            ::insert_into(service_requests::table)
            .values(&service_request)
            .returning(ServiceRequest::as_returning())
            .get_result::<ServiceRequest>(conn)
    {
        Ok(created_request) => {
            let response = Response {
                message: "Service request created successfully".to_string(),
                payload: Some(ResponseValue::ServiceRequest(created_request)),
            };
            Custom(Status::Created, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error creating service request: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
