use rocket::{ get, post, put, delete };
use domain::models::{ NewClient, UpdateClient };
use shared::response_models::Response;
use shared::request_guard::AdminGuard;
use rocket::serde::json::Json;
use rocket::response::status::Custom;
use application::user::{ create, update, delete, read };

#[get("/")]
pub async fn get_all_clients(_auth: AdminGuard) -> Custom<Json<Response>> {
    read::get_all_clients()
}
#[get("/<client_id>")]
pub async fn get_client(client_id: i32, _auth: AdminGuard) -> Custom<Json<Response>> {
    read::get_client_by_id(client_id)
}
#[post("/", data = "<client>")]
pub async fn create_client(
    mut client: Json<Vec<NewClient>>,
    _auth: AdminGuard
) -> Custom<Json<Response>> {
    for c in client.iter_mut() {
        c.created_by = Some(format!("super_admin_{}", _auth.user_id));
    }
    create::create_clients(client)
}
#[put("/<client_id>", data = "<client>")]
pub async fn update_client(
    client_id: i32,
    mut client: Json<UpdateClient>,
    _auth: AdminGuard
) -> Custom<Json<Response>> {
    client.updated_by = Some(format!("super_admin_{}", _auth.user_id));
    update::update_client(client_id, client)
}
#[delete("/<client_id>")]
pub async fn delete_client(client_id: i32, _auth: AdminGuard) -> Custom<Json<Response>> {
    delete::delete_client(client_id)
}
