use infrastructure::establish_connection;
use diesel::prelude::*;
use domain::models::{ ColoudNavCapture, Test };
use rocket::serde::json::Json;
use diesel::sql_query;
use std::format;
use serde_json;

pub fn create_test_capture(test: Json<ColoudNavCapture>) -> String {
    let connection = &mut establish_connection();
    let capturedata = serde_json::to_string(&test.capturedata).unwrap();
    let query = format!(
        "INSERT INTO tests (captureref, capturedatetime, capturedata) VALUES ({}, '{}', '{}')",
        test.captureref,
        test.capturedatetime,
        capturedata
    );
    match sql_query(query).load::<Test>(connection) {
        Ok(_) => {
            return "Test data created".to_string();
        }
        Err(err) => {
            panic!("Database error - {}", err);
        }
    }
}
