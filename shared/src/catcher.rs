use rocket::catch;
use rocket::Request;
use rocket::serde::json::Json;
use crate::response_models::Response;

#[catch(422)]
fn unprocessable_entity(req: &Request) -> Json<Response> {
    Json(Response {
        message: "Unprocessable Entity: The request was well-formed but was unable to be followed due to semantic errors.".to_string(),
        payload: None,
    })
}
#[catch(401)]
fn unauthorized() -> Json<Response> {
    Json(Response {
        message: "Unauthorized: The request has not been applied because it lacks valid authentication credentials for the target resource.".to_string(),
        payload: None,
    })
}
#[catch(404)]
fn not_found() -> Json<Response> {
    Json(Response {
        message: "Not Found: The server has not found anything matching the Request-URI.".to_string(),
        payload: None,
    })
}
#[catch(400)]
fn bad_request() -> Json<Response> {
    Json(Response {
        message: "Bad Request: The request could not be understood by the server due to malformed syntax.".to_string(),
        payload: None,
    })
}

pub fn user_catchers() -> Vec<rocket::Catcher> {
    rocket::catchers![not_found, unprocessable_entity, unauthorized, bad_request]
}
