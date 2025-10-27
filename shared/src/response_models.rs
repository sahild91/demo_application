use domain::models::*;
use rocket::serde::Serialize;
use rocket::serde::json::Json;

#[derive(Serialize)]
pub enum ResponseValue {
    TestCapture(Test),
    TestCaptures(Vec<Test>),
    AutoCapture(AutoRes),
    Clients(Vec<Client>),
    Client(Client),
    Roles(Vec<Role>),
    Role(Role),
    Permissions(Vec<Permission>),
    Permission(Permission),
    Users(Vec<User>),
    User(User),
    Login(LoginResponse),
    Errors(Vec<String>),
    UserCaptureMappings(Vec<UserCaptureMapping>),
    UserCaptureMapping(UserCaptureMapping),
    ServiceRequest(ServiceRequest),
    ServiceRequests(Vec<ServiceRequest>),
}

#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
pub struct Response {
    pub message: String,
    pub payload: Option<ResponseValue>,
}
#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
pub struct ResponseLogin {
    pub message: String,
    pub payload: Option<AuthPayload>,
}

#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
pub struct MessageResponse {
    pub message: String,
}
