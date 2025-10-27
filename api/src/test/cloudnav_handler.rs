use rocket::post;
use rocket::response::status::Custom;
use application::test::{ create, cloudnav };
use domain::models::{ ColoudNavCapture, AutoRes };
use rocket::serde::json::Json;
use rocket::http::Status;
use shared::request_guard::AuthGuard;
use tokio::task;

#[post("/", data = "<test>")]
pub fn create_test_capture(test: Json<ColoudNavCapture>, _auth: AuthGuard) -> Custom<String> {
    let captureref = test.captureref.clone();
    match cloudnav::compute_nav(test.capturedata.clone()) {
        Ok(nmea) => {
            let test_capture = AutoRes {
                captureref: captureref.clone(),
                errorstatus: "pass".to_string(),
                nmea: nmea,
            };
            task::spawn(async move {
                let result = create::create_test_capture(
                    rocket::serde::json::Json(test.into_inner())
                );
            });
            let response = serde_json::to_string(&test_capture).unwrap();
            Custom(Status::Ok, response)
        }
        Err(e) =>
            Custom(Status::InternalServerError, format!("Error processing cloudnav data: {}", e)),
    }
}
