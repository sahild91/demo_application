use rocket::{ get, post };
use shared::request_guard::AuthGuard;
use shared::utils;
use rocket::serde::json::Json;
use rocket::response::status::Custom;
use tokio::task;
use serde_json::Value;
#[post("/data", data = "<json_data>")]
pub fn capture_raw_data(json_data: Json<Value>, _auth: AuthGuard) -> Custom<String> {
    match utils::generate_capture_ref(json_data.clone().into_inner(), true) {
        Ok(hash_id) => {
            // let capture_map = NewUserCaptureMapping {
            //     user_id: _auth.user_id,
            //     session_id: _auth.session_id,
            //     captureid: hash_id.clone(),
            //     created_by: None,
            //     updated_by: None,
            //     created_at: None,
            //     updated_at: None,
            // };
            // match create::create_bearer_capture_mapping(Json(capture_map)) {
            //     Ok(_) => {
            let response = format!("capture_id: {}", hash_id.clone());
            task::spawn(async move {
                let file_name = format!("dump/{}.json", hash_id);
                utils::run_shell_script(file_name.as_str());
            });
            Custom(rocket::http::Status::Ok, response)
            // }
            // Err(e) => Custom(rocket::http::Status::InternalServerError, e),
            // }
        }
        Err(e) => {
            let response = format!("Error: {}", e);
            Custom(rocket::http::Status::InternalServerError, response)
        }
    }
}
#[get("/geo-points/<capture_id>")]
pub fn get_geo_points_by_capture_id(capture_id: String, _auth: AuthGuard) -> Custom<String> {
    let base_file_name = format!("dump/{}.json", capture_id);
    //check if json file exists i.e check if capture_id is valid
    match utils::get_file_data(base_file_name.as_str()) {
        Ok(_) => {
            let file_name = format!("dump/{}.json.bin.nmea.Points.geojson", capture_id);
            //check if geojson file exists i.e if scirpt have finished processing
            match utils::get_file_data(file_name.as_str()) {
                Ok(data) => Custom(rocket::http::Status::Ok, data),
                Err(_) => {
                    let response = format!("Error: capture_id {} nmea not ready yet", capture_id);
                    Custom(rocket::http::Status::Processing, response)
                }
            }
        }
        Err(_) => {
            let response = format!("Error: capture_id {} doesn't exist", capture_id);
            Custom(rocket::http::Status::InternalServerError, response)
        }
    }
}
#[get("/geo-layer0/<capture_id>")]
pub fn get_geo_layer_by_capture_id(capture_id: String, _auth: AuthGuard) -> Custom<String> {
    let base_file_name = format!("dump/{}.json", capture_id);
    //check if json file exists i.e check if capture_id is valid
    match utils::get_file_data(base_file_name.as_str()) {
        Ok(_) => {
            let file_name = format!("dump/{}.json.bin.nmea.Layer0.geojson", capture_id);
            match utils::get_file_data(file_name.as_str()) {
                Ok(data) => { Custom(rocket::http::Status::Ok, data) }
                Err(_) => {
                    let response = format!("Error: capture_id {} nmea not ready yet", capture_id);
                    Custom(rocket::http::Status::Processing, response)
                }
            }
        }
        Err(_) => {
            let response = format!("Error: capture_id {} doesn't exist", capture_id);
            Custom(rocket::http::Status::InternalServerError, response)
        }
    }
}
#[get("/nmea/<capture_id>")]
pub fn get_nmea_by_capture_id(capture_id: String, _auth: AuthGuard) -> Custom<String> {
    let base_file_name = format!("dump/{}.json", capture_id);
    //check if json file exists i.e check if capture_id is valid
    match utils::get_file_data(base_file_name.as_str()) {
        Ok(_) => {
            let file_name = format!("dump/{}.json.bin.nmea", capture_id);
            match utils::get_file_data(file_name.as_str()) {
                Ok(data) => Custom(rocket::http::Status::Ok, data),
                Err(_) => {
                    let response = "Error: capture_id {} nmea not ready yet".to_string();
                    Custom(rocket::http::Status::Processing, response)
                }
            }
        }
        Err(_) => {
            let response = format!("Error: capture_id {} doesn't exist", capture_id);
            Custom(rocket::http::Status::InternalServerError, response)
        }
    }
}

#[get("/test/geo-points")]
pub fn get_geo_points_test(_auth: AuthGuard) -> Custom<String> {
    let file_name = "dump/test.json.bin.nmea.Points.geojson";
    match utils::get_file_data(file_name) {
        Ok(data) => Custom(rocket::http::Status::Ok, data),
        Err(_) => {
            let response = "Error: test nmea not ready yet".to_string();
            Custom(rocket::http::Status::Processing, response)
        }
    }
}
