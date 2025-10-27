use rocket::{ get, post, put, delete };
use domain::models::*;
use shared::response_models::Response;
use shared::request_guard::{ PermissionGuard, AdminGuard };
use rocket::serde::json::Json;
use rocket::response::status::Custom;
use rocket::http::Status;
use shared::utils::check_get_permission;
use application::user::{ create, update, delete, read };

#[get("/")]
pub async fn get_all_roles(_auth: PermissionGuard) -> Custom<Json<Response>> {
    if !check_get_permission(&_auth, "roles") {
        return Custom(
            Status::Forbidden,
            Json(Response {
                message: "You do not have permission to access this resource".to_string(),
                payload: None,
            })
        );
    }
    read::get_all_roles()
}
#[get("/<role_id>")]
pub async fn get_role(role_id: i32, _auth: PermissionGuard) -> Custom<Json<Response>> {
    if _auth.role_id != role_id && !check_get_permission(&_auth, "roles") {
        return Custom(
            Status::Forbidden,
            Json(Response {
                message: "You do not have permission to access this resource".to_string(),
                payload: None,
            })
        );
    }
    read::get_role_by_id(role_id)
}
#[post("/", data = "<role>")]
pub async fn create_role(role: Json<Vec<NewRoleDTO>>, _auth: AdminGuard) -> Custom<Json<Response>> {
    create::create_roles(role,_auth.user_id)
}
#[put("/<role_id>", data = "<role>")]
pub async fn update_role(
    role_id: i32,
    role: Json<UpdateRole>,
    _auth: AdminGuard
) -> Custom<Json<Response>> {
    update::update_role(role_id, role)
}
#[delete("/<role_id>")]
pub async fn delete_role(role_id: i32, _auth: AdminGuard) -> Custom<Json<Response>> {
    delete::delete_role(role_id)
}
#[get("/<role_id>/permissions")]
pub async fn get_role_permissions(role_id: i32) -> Custom<Json<Response>> {
    read::get_role_permissions(role_id)
}
#[post("/<role_id>/permissions", data = "<permissions>")]
pub async fn create_role_permission(
    role_id: i32,
    mut permissions: Json<Vec<NewPermission>>,
    _auth: AdminGuard
) -> Custom<Json<Response>> {
    for p in permissions.iter_mut() {
        p.role_id = Some(role_id);
    }
    create::create_permissions(permissions)
}
#[put("/<role_id>/permissions/<permission_id>", data = "<permission>")]
pub async fn update_role_permission(
    role_id: i32,
    permission_id: i32,
    permission: Json<UpdatePermission>,
    _auth: AdminGuard
) -> Custom<Json<Response>> {
    update::update_role_permission(permission_id, role_id, permission)
}
#[delete("/<role_id>/permissions/<permission_id>")]
pub async fn delete_role_permission(
    role_id: i32,
    permission_id: i32,
    _auth: AdminGuard
) -> Custom<Json<Response>> {
    delete::delete_role_permission(role_id, permission_id)
}
