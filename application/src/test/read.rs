
use infrastructure::establish_connection;
use diesel::prelude::*;
use domain::models::Test;
use diesel::sql_query;
use std::format;

pub fn get_captured_data(device_id:i32)->Vec<Test> {

    let connection = &mut establish_connection();
    let query=format!("SELECT * FROM tests WHERE captureref = {}",device_id);
    let results = sql_query(query).load::<Test>(connection);
    match results {
        Ok(mut capture_data) => {
            capture_data.sort();
            return capture_data
           
        }
        Err(err) => {
            panic!("Database error - {}", err);
        }
    }

   
}

pub fn get_all_captured_data()->Vec<Test> {

    let connection = &mut establish_connection();
    let query = "SELECT * FROM tests";
    let results = sql_query(query).load::<Test>(connection);
    match results {
        Ok(mut capture_data) => {
            capture_data.sort();
            return capture_data
           
        }
        Err(err) => {
            panic!("Database error - {}", err);
        }
    }
}
