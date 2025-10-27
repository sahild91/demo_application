use shared::request_guard::AuthGuard;
use rocket::{ post, response::status::Custom };
use domain::models::{ NewMqttData, MqttDataDTO };
use rocket::serde::json::Json;
use application::nav::create;
use chrono::{ DateTime, Utc };

#[post("/", format = "application/json", data = "<data>")]
pub fn mqtt_data(data: Json<MqttDataDTO>, _auth: AuthGuard) -> Custom<String> {
    let data = data.into_inner();
    let start_timestamp = data.start_timestamp.parse::<DateTime<Utc>>().expect("Invalid timestamp");
    let capture_timestamp = data.capture_timestamp
        .parse::<DateTime<Utc>>()
        .expect("Invalid timestamp");
    let capture_data = NewMqttData {
        session_id: _auth.session_id,
        user_id: _auth.user_id,
        start_timestamp: start_timestamp.naive_utc(),
        capture_timestamp: capture_timestamp.naive_utc(),
        capture_uuid: data.capture_uuid,
        capture_packet_index: data.capture_packet_index,
        capture_packet_length: data.capture_packet_length,
        capture_packet: data.capture_packet.as_bytes().to_vec(),
        additional_info: data.additional_info,
        total_data_length: data.total_data_length,
        dtype: data.dtype,
        dsize: data.dsize,
    };

    //println!("Created NewMqttData: {:?}", capture_data);

    match create::push_mqtt_data(capture_data) {
        Ok(_) => {
            let response = format!("mqtt_data");
            Custom(rocket::http::Status::Ok, response)
        }
        Err(e) => {
            let response = format!("Error: {}", e);
            Custom(rocket::http::Status::InternalServerError, response)
        }
    }
}
