use domain::models::*;
use infrastructure::establish_connection;
use diesel::prelude::*;
use rocket::response::status::Custom;
use shared::response_models::{ Response, ResponseValue };
use rocket::serde::json::Json;
use rocket::http::Status;

pub fn get_all_service_requests() -> Custom<Json<Response>> {
    use infrastructure::schema::service_requests::dsl::*;
    let conn = &mut establish_connection();

    match service_requests.select(ServiceRequest::as_select()).load::<ServiceRequest>(conn) {
        Ok(requests) => {
            let response = Response {
                message: "Service requests retrieved successfully".to_string(),
                payload: Some(ResponseValue::ServiceRequests(requests)),
            };
            Custom(Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error retrieving service requests: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}

pub fn get_service_request_by_id(id: i32) -> Custom<Json<Response>> {
    use infrastructure::schema::service_requests::dsl::*;
    let conn = &mut establish_connection();

    match
        service_requests
            .filter(_id.eq(id))
            .select(ServiceRequest::as_select())
            .first::<ServiceRequest>(conn)
    {
        Ok(request) => {
            let response = Response {
                message: "Service request retrieved successfully".to_string(),
                payload: Some(ResponseValue::ServiceRequest(request)),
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
                message: format!("Error retrieving service request: {}", e),
                payload: None,
            };
            Custom(Status::InternalServerError, Json(response))
        }
    }
}
