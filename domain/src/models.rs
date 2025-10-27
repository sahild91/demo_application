// domain/src/models.rs

use infrastructure::schema::*;
use diesel::{ prelude::*};
use rocket::serde::{ Deserialize, Serialize };
use chrono::NaiveDateTime;
use std::cmp::{ Ord, Eq, PartialOrd, PartialEq };
use serde_json::Value;

#[derive(Queryable, Serialize, Ord, Eq, PartialEq, PartialOrd, QueryableByName, Selectable, Clone)]
#[diesel(table_name = service_requests)]
pub struct ServiceRequest {
    pub _id: i32,
    pub client_id: i32,
    pub user_id: i32,
    pub request_type: String,
    pub description: Option<String>,
    pub status: String,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Queryable, Serialize, Eq, PartialEq, QueryableByName, Selectable, Clone)]
#[diesel(table_name = processed_data)]
pub struct ProcessedData {
    pub data_id: i32,
    pub captureid: String,
    pub captureref: Option<String>,
    pub capture_time: NaiveDateTime,
    pub layer0_data: Option<Value>,
    pub geojson_data: Option<Value>,
    pub nmea_data: Option<String>,
    pub additional_info: Option<Value>,
    pub stdout: Option<String>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct VerifyOTP {
    pub new_password: String,
    pub otp: i32,
}
#[derive(Serialize, Deserialize)]
pub struct ResetPassword {
    pub email: Option<String>,
    pub user_name: Option<String>,
}

#[derive(Queryable, Serialize, Ord, Eq, PartialEq, PartialOrd, QueryableByName, Selectable, Clone)]
pub struct Otp {
    pub _id: i32,
    pub user_email: Option<String>,
    pub verification_code: i32,
    pub created_on: Option<NaiveDateTime>,
    pub is_password_reset: bool,
    pub attempts: Option<i32>,
    pub last_attempt_on: Option<NaiveDateTime>,
}

#[derive(Insertable, Serialize, Deserialize)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = otps)]
pub struct NewOtp {
    pub user_email: String,
    pub verification_code: i32,
    pub is_password_reset: Option<bool>,
}
#[derive(Serialize)]
pub struct AuthPayload {
    pub JWT: String,
    pub user_id: i32,
    pub role_id: i32,
    pub mqtt_enabled: bool,
}

// #[derive(Deserialize, Serialize, Clone)]
// pub struct MQTTData {
//     pub captureref: String,
//     pub timestamp: Option<NaiveDateTime>,
//     pub encrypted_data: Vec<u8>,
// }
#[derive(
    Queryable,
    Serialize,
    Deserialize,
    Eq,
    PartialEq,
    QueryableByName,
    Selectable
)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = mqtt_data)]
pub struct MqttData {
    pub _id: i32,
    pub user_id: i32,
    pub session_id: i32,
    pub start_timestamp: NaiveDateTime,
    pub capture_timestamp: NaiveDateTime,
    pub capture_uuid: String,
    pub capture_packet_index: i32,
    pub capture_packet_length: i32,
    pub capture_packet: Vec<u8>,
    pub additional_info: Option<Value>,
    pub total_data_length: i32,
    pub dtype: String,
    pub dsize: i32,
}
#[derive(Insertable, Deserialize, Serialize, Clone)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = mqtt_data)]
#[derive(Debug)]
pub struct NewMqttData {
    pub start_timestamp: NaiveDateTime,
    pub capture_timestamp: NaiveDateTime,
    pub user_id: i32,
    pub session_id: i32,
    pub capture_uuid: String,
    pub capture_packet_index: i32,
    pub capture_packet_length: i32,
    pub capture_packet: Vec<u8>,
    pub additional_info: Option<Value>,
    pub total_data_length: i32,
    pub dtype: String,
    pub dsize: i32,
}
#[derive(Deserialize, Serialize, Clone)]
pub struct MqttDataDTO {
    pub start_timestamp: String,
    pub capture_timestamp: String,
    pub capture_uuid: String,
    pub capture_packet_index: i32,
    pub capture_packet_length: i32,
    pub capture_packet: String,
    pub additional_info: Option<Value>,
    pub total_data_length: i32,
    pub dtype: String,
    pub dsize: i32,
}

#[derive(Queryable, Serialize, Ord, Eq, PartialEq, PartialOrd, QueryableByName, Selectable, Clone)]
#[diesel(table_name = users)]
pub struct User {
    pub user_id: i32,
    pub client_id: i32,
    pub mqtt_enabled: bool,
    pub email: Option<String>,
    pub user_name: String,
    pub password_hash: String,
    // pub is_verified: bool,
    pub role_id: i32,
    pub first_login: bool,
    pub created_by: Option<i32>,
    pub updated_by: Option<i32>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
#[derive(Insertable, Deserialize, Serialize, Clone)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = users)]
pub struct NewUser {
    pub client_id: i32,
    pub mqtt_enabled: bool,
    pub email: Option<String>,
    pub user_name: String,
    pub password_hash: Option<String>,
    pub role_id: Option<i32>,
    pub created_by: Option<i32>,
    pub updated_by: Option<i32>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
#[derive(Insertable, Deserialize, Serialize, Clone, AsChangeset)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = users)]
pub struct UpdateUser {
    pub client_id: Option<i32>,
    pub mqtt_enabled: Option<bool>,
    pub email: Option<String>,
    pub user_name: Option<String>,
    pub password_hash: Option<String>,
    pub role_id: Option<i32>,
    pub updated_by: Option<i32>,
    pub updated_at: Option<NaiveDateTime>,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct UserLogin {
    pub user_name: String,
    pub password: String,
}
#[derive(Queryable, Serialize, Ord, Eq, PartialEq, PartialOrd, QueryableByName, Selectable, Clone)]
pub struct UserSession {
    pub session_id: i32,
    pub user_id: i32,
    pub session_token: String,
    pub exp_time: NaiveDateTime,
    pub login_time: Option<NaiveDateTime>,
    pub logout_time: Option<NaiveDateTime>,
}
#[derive(Insertable, Deserialize, Serialize, Clone)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = user_sessions)]
pub struct NewUserSession {
    pub user_id: i32,
    pub session_token: String,
    pub exp_time: NaiveDateTime,
    pub login_time: Option<NaiveDateTime>,
    pub logout_time: Option<NaiveDateTime>,
}
#[derive(Queryable, Serialize, Eq, PartialEq, QueryableByName, Selectable)]
#[diesel(table_name = raw_data)]
pub struct RawData {
    pub raw_id: i32,
    pub captureid: String,
    pub captureref: String,
    pub capture_time: Option<NaiveDateTime>,
    pub encrypted_data: Option<Vec<u8>>,
    pub additional_info: Option<Value>,
    pub capturedata: Value,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct RawDataDTO {
    pub captureref: String,
    pub capturedata: Value,
    pub capture_time: Option<NaiveDateTime>,
    pub encrypted_data: Option<Vec<u8>>,
    pub additional_info: Option<Value>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
#[derive(Insertable, Deserialize, Serialize, Clone)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = raw_data)]
pub struct NewRawData {
    pub captureid: String,
    pub captureref: String,
    pub capturedata: Value,
    pub capture_time: Option<NaiveDateTime>,
    pub encrypted_data: Option<Vec<u8>>,
    pub additional_info: Option<Value>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}

#[derive(Serialize)]
pub struct Firmware {
    pub version_name: String,
    pub file_data: Vec<u8>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}

#[derive(Serialize)]
pub struct VersionInfo {
    pub version_name: String,
    pub link: String,
}
//bearer_capture_mapping
#[derive(Queryable, Serialize, Ord, Eq, PartialEq, PartialOrd, QueryableByName, Selectable, Clone)]
#[diesel(table_name = user_capture_mappings)]
pub struct UserCaptureMapping {
    pub _id: i32,
    pub user_id: i32,
    pub session_id: i32,
    pub captureid: String,
    pub captureref: String,
    pub capture_time: Option<NaiveDateTime>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
#[derive(Insertable, Deserialize, Serialize, Clone)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = user_capture_mappings)]
pub struct NewUserCaptureMapping {
    pub user_id: i32,
    pub session_id: i32,
    pub captureid: Option<String>,
    pub captureref: Option<String>,
    pub capture_time: Option<NaiveDateTime>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user_id: i32,
}
#[derive(Serialize, Deserialize)]
pub struct JWTPayload {
    pub role_id: i32,
    pub session_token: String,
    pub session_id: i32,
    pub user_id: i32,
    pub client_id: i32,
    pub iat: usize,
}

#[derive(Queryable, Serialize, Ord, Eq, PartialEq, PartialOrd, QueryableByName, Selectable)]
pub struct Test {
    pub _id: i32,
    pub capturedatetime: NaiveDateTime,
    pub captureref: i32,
    pub capturedata: Vec<u8>,
}
#[derive(Insertable, Deserialize, Serialize, Clone)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = tests)]
pub struct ColoudNavCapture {
    pub capturedatetime: NaiveDateTime,
    pub captureref: i32,
    pub capturedata: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
pub struct AutoRes {
    pub captureref: i32,
    pub errorstatus: String,
    pub nmea: String,
}

#[derive(Queryable, Serialize, Ord, Eq, PartialEq, PartialOrd, QueryableByName, Selectable, Clone)]
#[diesel(table_name = clients)]
pub struct Client {
    pub client_id: i32,
    pub org_id: String,
    pub client_name: String,
    pub api_endpoint: Option<String>,
    pub encryption_key: Option<Vec<u8>>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}

#[derive(Insertable, Deserialize, Serialize, Clone)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = clients)]
pub struct NewClient {
    pub org_id: String,
    pub client_name: String,
    pub api_endpoint: Option<String>,
    pub encryption_key: Option<Vec<u8>>,
    pub created_by: Option<String>,
    // pub updated_by: Option<String>,
    // pub created_at: Option<NaiveDateTime>,
    // pub updated_at: Option<NaiveDateTime>,
}
#[derive(Insertable, Deserialize, Serialize, Clone, AsChangeset)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = clients)]
pub struct UpdateClient {
    pub org_id: Option<String>,
    pub client_name: Option<String>,
    pub api_endpoint: Option<String>,
    pub encryption_key: Option<Vec<u8>>,
    pub updated_by: Option<String>,
}

#[derive(Queryable, Serialize, Ord, Eq, PartialEq, PartialOrd, QueryableByName, Selectable, Clone)]
#[diesel(table_name = roles)]
pub struct Role {
    pub role_id: i32,
    pub role_name: String,
    // pub permissions: serde_json::Value,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
#[derive(Deserialize, Serialize, Clone)]
pub struct NewRoleDTO {
    pub role_name: String,
    pub permissions: Option<Vec<NewPermission>>,
}

#[derive(Insertable, Deserialize, Serialize, Clone)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = roles)]
pub struct NewRole {
    pub role_name: String,
    // pub permissions: serde_json::Value,
    pub created_by: Option<String>,
}
#[derive(Insertable, Deserialize, Serialize, Clone, AsChangeset)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = roles)]
pub struct UpdateRole {
    pub role_name: String,
    // pub permissions: serde_json::Value,
    pub updated_by: Option<String>,
}
#[derive(Queryable, Serialize, Ord, Eq, PartialEq, PartialOrd, QueryableByName, Selectable, Clone)]
#[diesel(table_name = permissions)]
pub struct Permission {
    pub _id: i32,
    pub role_id: i32,
    pub table_name: String,
    pub is_global: bool,
    pub can_insert: bool,
    pub can_update: bool,
    pub can_delete: bool,
    pub can_read: bool,
    // pub is_field_level_permissions: bool,
    // pub field_level_permissions: Option<serde_json::Value>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
#[derive(Insertable, Deserialize, Serialize, Clone)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = permissions)]
pub struct NewPermission {
    pub role_id: Option<i32>,
    pub table_name: String,
    pub is_global: bool,
    pub can_insert: bool,
    pub can_update: bool,
    pub can_delete: bool,
    pub can_read: bool,
    // pub is_field_level_permissions: bool,
    // pub field_level_permissions: Option<serde_json::Value>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}

#[derive(Insertable, Deserialize, Serialize, Clone, AsChangeset)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = permissions)]
pub struct UpdatePermission {
    // pub role_id: Option<i32>,
    // pub table_name: Option<String>,
    pub can_insert: Option<bool>,
    pub can_update: Option<bool>,
    pub can_delete: Option<bool>,
    pub can_read: Option<bool>,
    // pub field_level_permissions: Option<serde_json::Value>,
    pub updated_at: Option<NaiveDateTime>,
}

#[derive(Deserialize)]
pub struct ChangePassword {
    pub user_name: String,
    pub old_password: String,
    pub new_password: String,
}

#[derive(Insertable, Deserialize, Serialize, Clone)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = service_requests)]
pub struct NewServiceRequest {
    pub client_id: i32,
    pub user_id: i32,
    pub request_type: String,
    pub description: Option<String>,
    pub status: String,
}

#[derive(Insertable, Deserialize, Serialize, Clone, AsChangeset)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = service_requests)]
pub struct UpdateServiceRequest {
    pub request_type: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
}
