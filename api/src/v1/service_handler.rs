use rocket::{ get, post, put, delete, routes };
use rocket::serde::json::Json;
use shared::request_guard::AdminGuard;
use rocket::response::status::Custom;
use shared::response_models::Response;
use domain::models::*;
use application::service::{ create, read, update, delete as service_delete };

#[get("/")]
pub fn get_all_service_requests() -> Custom<Json<Response>> {
    read::get_all_service_requests()
}

#[get("/<id>")]
pub fn get_service_request_by_id(id: i32) -> Custom<Json<Response>> {
    read::get_service_request_by_id(id)
}

#[post("/", data = "<service_request>")]
pub fn create_service_request(
    _admin: AdminGuard,
    service_request: Json<NewServiceRequest>
) -> Custom<Json<Response>> {
    create::create_service_request(service_request)
}

#[put("/<id>", data = "<service_request>")]
pub fn update_service_request(
    _admin: AdminGuard,
    id: i32,
    service_request: Json<UpdateServiceRequest>
) -> Custom<Json<Response>> {
    update::update_service_request(id, service_request)
}

#[delete("/<id>")]
pub fn delete_service_request(_admin: AdminGuard, id: i32) -> Custom<Json<Response>> {
    service_delete::delete_service_request(id)
}

pub fn service_routes() -> Vec<rocket::Route> {
    routes![
        get_all_service_requests,
        get_service_request_by_id,
        create_service_request,
        update_service_request,
        delete_service_request
    ]
}
