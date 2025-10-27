use rocket::{ get, post };
use serde_json::Value;
use shared::request_guard::AuthGuard;
use shared::response_models::Response;
use application::nav::{ create, read };
use shared::utils;
use rocket::serde::json::Json;
use domain::models::*;
use rocket::response::status::Custom;

#[post("/data", data = "<json_data>")]
pub fn capture_raw_data(json_data: Json<RawDataDTO>, _auth: AuthGuard) -> Custom<String> {
    match utils::generate_capture_ref_v2() {
        Ok(hash_id) => {
            let raw_data = NewRawData {
                captureid: hash_id.clone(),
                captureref: json_data.captureref.clone(),
                capture_time: json_data.capture_time.clone(),
                capturedata: json_data.capturedata.clone(),
                additional_info: json_data.additional_info.clone(),
                created_by: Some(_auth.user_id.to_string()),
                encrypted_data: None,
                updated_by: None,
                created_at: None,
                updated_at: None,
            };
            match create::process_raw_data(Json(raw_data), _auth.user_id, _auth.session_id) {
                Ok(_) => {
                    let response: String = format!("capture_id: {}", hash_id.clone());
                    tokio::task::spawn(async move {
                        utils::run_shell_script_v2(&hash_id.clone());
                    });
                    Custom(rocket::http::Status::Ok, response)
                }
                Err(e) => Custom(rocket::http::Status::InternalServerError, e),
            }
        }
        Err(e) => {
            let response = format!("Error: {}", e);
            Custom(rocket::http::Status::InternalServerError, response)
        }
    }
}

#[get("/geo-points/<capture_id>")]
pub fn get_geo_points_by_capture_id(
    capture_id: String,
    _auth: AuthGuard
) -> Result<Custom<Option<Value>>, Custom<String>> {
    match read::get_processed_data_by_captureref(capture_id) {
        Ok(data) => Ok(Custom(rocket::http::Status::Ok, data.geojson_data)),
        Err(e) => Err(e),
    }
}

#[get("/geo-layer0/<capture_id>")]
pub fn get_geo_layer_by_capture_id(
    capture_id: String,
    _auth: AuthGuard
) -> Result<Custom<Option<Value>>, Custom<String>> {
    match read::get_processed_data_by_captureref(capture_id) {
        Ok(data) => Ok(Custom(rocket::http::Status::Ok, data.geojson_data)),
        Err(e) => Err(e),
    }
}

#[get("/nmea/<capture_id>")]
pub fn get_nmea_by_capture_id(
    capture_id: String,
    _auth: AuthGuard
) -> Result<Custom<Option<String>>, Custom<String>> {
    match read::get_processed_data_by_captureref(capture_id) {
        Ok(data) => Ok(Custom(rocket::http::Status::Ok, data.nmea_data)),
        Err(e) => Err(e),
    }
}

#[get("/captures?<captureref>")]
pub fn get_capture_map(
    captureref: Option<String>,
    _auth: AuthGuard
) -> Custom<Json<Response>> {
    println!("captureref: {:?}", captureref);

    let capture_ref = captureref
        .as_ref()
        .map(|r| r.replace('_', " "));

    read::get_user_capture_mapping(capture_ref, None, None, None)
}
