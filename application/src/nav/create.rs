use crate::nav::delete;
use diesel::prelude::*;
use domain::models::{NewMqttData, NewRawData, NewUserCaptureMapping, UserCaptureMapping};
use infrastructure::establish_connection;
use infrastructure::schema::mqtt_data;
use rocket::serde::json::Json;

pub fn create_bearer_capture_mapping(
    user_capture_mapping: Json<NewUserCaptureMapping>,
) -> Result<UserCaptureMapping, String> {
    use infrastructure::schema::user_capture_mappings::dsl::*;
    let connection = &mut establish_connection();

    let new_mapping = NewUserCaptureMapping {
        user_id: user_capture_mapping.user_id,
        session_id: user_capture_mapping.session_id,
        capture_time: user_capture_mapping.capture_time.clone(),
        captureid: user_capture_mapping.captureid.clone(),
        captureref: user_capture_mapping.captureref.clone(),
        created_by: user_capture_mapping.created_by.clone(),
        updated_by: user_capture_mapping.updated_by.clone(),
        created_at: user_capture_mapping.created_at,
        updated_at: user_capture_mapping.updated_at,
    };

    match diesel::insert_into(user_capture_mappings)
        .values(&new_mapping)
        .get_result::<UserCaptureMapping>(connection)
    {
        Ok(inserted_mapping) => Ok(inserted_mapping),
        Err(e) => Err(e.to_string()),
    }
}
pub fn process_raw_data(
    new_data: Json<NewRawData>,
    user_id: i32,
    session: i32,
) -> Result<(), String> {
    let connection = &mut establish_connection();
    let bearer_capture_mapping = NewUserCaptureMapping {
        user_id: user_id,
        session_id: session,
        captureref: Some(new_data.captureref.clone()),
        captureid: Some(new_data.captureid.clone()),
        capture_time: new_data.capture_time.clone(),
        created_by: Some(user_id.to_string()),
        updated_by: Some(user_id.to_string()),
        created_at: None,
        updated_at: None,
    };
    //let capture_id = new_data.captureid.clone();
    //insert data into bearer_capture_mappings
    match create_bearer_capture_mapping(Json(bearer_capture_mapping)) {
        Ok(_) => {
            let new_raw = NewRawData {
                captureid: new_data.captureid.clone(),
                captureref: new_data.captureref.clone(),
                capturedata: new_data.capturedata.clone(),
                created_by: new_data.created_by.clone(),
                additional_info: new_data.additional_info.clone(),
                capture_time: new_data.capture_time.clone(),
                encrypted_data: None,
                updated_by: None,
                created_at: None,
                updated_at: None,
            };
            match diesel::insert_into(infrastructure::schema::raw_data::table)
                .values(&new_raw)
                .execute(connection)
            {
                Ok(_) => Ok(()),
                Err(e) => {
                    delete::remove_user_capture_mapping(UserCaptureMapping {
                        _id: 0,
                        session_id: session,
                        user_id: user_id,
                        captureid: new_data.captureid.clone(),
                        captureref: new_data.captureref.clone(),
                        capture_time: new_data.capture_time.clone(),
                        created_by: None,
                        updated_by: None,
                        created_at: None,
                        updated_at: None,
                    });
                    Err(e.to_string())
                }
            }
        }
        Err(e) => Err(e.to_string()),
    }
}

pub fn push_mqtt_data(mqtt_data: NewMqttData) -> Result<(), String> {
    let connection = &mut establish_connection();
    //println!("Pushing data to the mqtt_data table: {:?}", mqtt_data);
    match diesel::insert_into(mqtt_data::table)
        .values(&mqtt_data)
        .on_conflict((
            mqtt_data::capture_timestamp,
            mqtt_data::capture_uuid,
            mqtt_data::capture_packet_index,
        ))
        .do_nothing()
        .execute(connection)
    {
        Ok(_) => {
            print!(
                "Successfully pushed data to the mqtt_data table: {:?}",
                mqtt_data
            );
            Ok(())
        }
        Err(e) => {
            println!("Error while pushing data to the mqtt_data table: {:?}", e.to_string());
            Err(e.to_string())
        }
    }
}
