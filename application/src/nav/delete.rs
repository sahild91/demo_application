use domain::models::UserCaptureMapping;
use infrastructure::establish_connection;
use diesel::prelude::*;
use diesel::sql_query;

pub fn remove_user_capture_mapping(user_capture_mapping: UserCaptureMapping) {
    let connection = &mut establish_connection();

    let query = format!(
        "DELETE FROM user_capture_mappings WHERE user_id = {} AND session_id = {} AND captureid = '{}'",
        user_capture_mapping.user_id,
        user_capture_mapping.session_id,
        user_capture_mapping.captureid
    );
    match sql_query(query).execute(connection) {
        Ok(_) => {}
        Err(e) => {
            println!("Error: {}", e);
        }
    }
}
