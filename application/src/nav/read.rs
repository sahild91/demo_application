use domain::models::*;
use infrastructure::establish_connection;
use diesel::prelude::*;
use diesel::sql_query;
use rocket::response::status::Custom;
use chrono::NaiveDateTime;
use rocket::serde::json::Json;
use shared::response_models::Response;
use shared::response_models::ResponseValue;

pub fn get_raw_data_by_captureref(captureref: String) -> Result<(), ()> {
    let connection = &mut establish_connection();
    let query = format!("SELECT * FROM raw_data WHERE captureref = '{}'", captureref);
    match sql_query(query).load::<RawData>(connection) {
        Ok(data) => {
            if data.len() == 1 { Ok(()) } else { Err(()) }
        }
        Err(_) => Err(()),
    }
}

pub fn get_processed_data_by_captureref(
    capture_id: String
) -> Result<ProcessedData, Custom<String>> {
    use infrastructure::schema::processed_data::dsl::*;

    let connection = &mut establish_connection();

    match
        processed_data
            .filter(captureid.eq(capture_id.clone()))
            .limit(1)
            .load::<ProcessedData>(connection)
    {
        Ok(data) => {
            if data.len() == 1 {
                Ok(data[0].clone())
            } else {
                Err(
                    Custom(
                        rocket::http::Status::NotFound,
                        format!("Error: Capture_id {} doesn't exist", capture_id)
                    )
                )
            }
        }
        Err(e) => Err(Custom(rocket::http::Status::InternalServerError, format!("Error: {}", e))),
    }
}
pub fn get_user_capture_mapping(
    capture_ref: Option<String>,
    capture_id: Option<String>,
    start_time: Option<NaiveDateTime>,
    end_time: Option<NaiveDateTime>
) -> Custom<Json<Response>> {
    use infrastructure::schema::user_capture_mappings::dsl::*;

    let connection = &mut establish_connection();
    let mut query = user_capture_mappings.into_boxed();

    if let Some(capture_ref) = capture_ref {
        query = query.filter(captureref.eq(capture_ref));
    }
    if let Some(capture_id) = capture_id {
        query = query.filter(captureid.eq(capture_id));
    }
    if let Some(start_time) = start_time {
        query = query.filter(capture_time.ge(start_time));
    }
    if let Some(end_time) = end_time {
        query = query.filter(capture_time.le(end_time));
    }

    match query.load::<UserCaptureMapping>(connection) {
        Ok(data) => {
            let response = Response {
                message: "User Capture Mapping retrieved successfully".to_string(),
                payload: Some(ResponseValue::UserCaptureMappings(data)),
            };
            Custom(rocket::http::Status::Ok, Json(response))
        }
        Err(e) => {
            let response = Response {
                message: format!("Error retrieving User Capture Mapping: {}", e),
                payload: None,
            };
            Custom(rocket::http::Status::InternalServerError, Json(response))
        }
    }
}
