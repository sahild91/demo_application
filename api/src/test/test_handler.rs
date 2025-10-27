use rocket::{ get, post };
use rocket::response::status::Custom;
use application::test::{ read, create, cloudnav };
use domain::models::{ ColoudNavCapture, AutoRes };
use rocket::serde::json::Json;
use shared::request_guard::AuthGuard;
use tokio::task;
use rocket::http::Status;

#[get("/")]
pub fn get_test_capture(_auth: AuthGuard) -> Custom<String> {
    let test_capture = read::get_all_captured_data();
    let response = serde_json::to_string(&test_capture).unwrap();
    Custom(rocket::http::Status::Ok, response)
}

#[get("/<device_id>")]
pub fn get_test_capture_by_device_id(device_id: i32, _auth: AuthGuard) -> Custom<String> {
    let test_capture = read::get_captured_data(device_id);
    let response = serde_json::to_string(&test_capture).unwrap();
    Custom(rocket::http::Status::Ok, response)
}
#[post("/", data = "<test>")]
pub fn create_test_capture(test: Json<ColoudNavCapture>, _auth: AuthGuard) -> Custom<String> {
    let response = create::create_test_capture(test);
    Custom(rocket::http::Status::Ok, response)
}
#[get("/geo-points")]
pub fn get_geo_points(_auth: AuthGuard) -> Custom<String> {
    todo!()
    // let geo_points = cloudnav::compute_geo_points();
    // match geo_points {
    //     Ok(points) => { Custom(rocket::http::Status::Ok, points) }
    //     Err(e) => {
    //         let response = format!("Error: {}", e);
    //         Custom(rocket::http::Status::InternalServerError, response)
    //     }
    // }
}
#[post("/geo-points", data = "<test>")]
pub fn create_geo_points(test: Json<ColoudNavCapture>, _auth: AuthGuard) -> Custom<String> {
    let captureref = test.captureref.clone();
    match cloudnav::compute_nav_v2(test.clone().into_inner()) {
        Ok(nmea) => {
            let test_capture = AutoRes {
                captureref: captureref.clone(),
                errorstatus: "pass".to_string(),
                nmea: nmea,
            };
            task::spawn(async move {
                create::create_test_capture(rocket::serde::json::Json(test.into_inner()));
            });
            let response = serde_json::to_string(&test_capture).unwrap();
            Custom(Status::Ok, response)
        }
        Err(e) => {
            println!("Error processing cloudnav data: {}", e);
            return Custom(
                Status::InternalServerError,
                format!("Error processing cloudnav data: {}", e)
            );
        }
    }
}

#[post("/script", data = "<test>")]
pub fn run_script(test: Json<ColoudNavCapture>, _auth: AuthGuard) -> Custom<String> {
    match cloudnav::run_script(test.into_inner()) {
        Ok(nmea) => { Custom(Status::Ok, nmea) }
        Err(e) => { Custom(Status::InternalServerError, e) }
    }
}
