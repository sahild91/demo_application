#[macro_use]
extern crate rocket;
use api::{ test, v1, v2 };
use rocket::fs::FileServer;
use shared::catcher;
use tokio_postgres::NoTls;
use dotenvy::dotenv;
use std::env;
use futures::{ stream, StreamExt };
use futures::{ FutureExt, TryStreamExt };
use shared::utils;
#[tokio::main]
async fn main() {
    //***************Code to execute cloudnav shell script comming fro mqtt *****************/
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set.");
    let (client, mut connection) = tokio_postgres::connect(&database_url, NoTls).await.unwrap();
    // Make transmitter and receiver.
    let (tx, rx) = futures_channel::mpsc::unbounded();
    let stream = stream
        ::poll_fn(move |cx| connection.poll_message(cx))
        .map_err(|e| panic!("{}", e));
    let connection = stream.forward(tx).map(|r| r.unwrap());
    tokio::spawn(connection);
    // Listen for notifications on a specific channel
    client.execute("LISTEN cloudnav;", &[]).await.unwrap();

    tokio::spawn(async move {
        let notifications = rx
            .filter_map(|m| {
                match m {
                    tokio_postgres::AsyncMessage::Notification(n) => {
                        println!("Notification {:?}", n);
                        utils::run_shell_script_v2(n.payload());
                        futures_util::future::ready(Some(n))
                    }
                    _ => futures_util::future::ready(None),
                }
            })
            .collect::<Vec<_>>().await;

        // All notifications?
        println!("All notifications {:?}", notifications);
    });
    //***************Code to execute cloudnav shell script comming fro mqtt *****************/
    let _ = rocket().launch().await;
}

// #[launch]
fn rocket() -> rocket::Rocket<rocket::Build> {
    let figment = rocket::Config::figment();
    let static_path: String = figment
        .extract_inner("global.static_path")
        .unwrap_or_else(|_| "static".into());
    rocket
        ::build()
        .mount("/api/v1/static", FileServer::from(static_path))
        .mount(
            "/api/v1/firmware",
            routes![
                v1::firmware_handler::list_version,
                v1::firmware_handler::upload_version,
                v1::firmware_handler::update_version,
                v1::firmware_handler::delete_version
            ]
        )
        .mount(
            "/api/cloudnav/test",
            routes![
                test::test_handler::get_test_capture,
                test::test_handler::get_test_capture_by_device_id,
                test::test_handler::create_test_capture,
                test::test_handler::get_geo_points,
                test::test_handler::create_geo_points,
                test::test_handler::run_script
            ]
        )
        .mount("/api/cloudnav/auto", routes![test::cloudnav_handler::create_test_capture])
        .mount(
            "/api/v1/cloudnav",
            routes![
                v1::capture_handler::capture_raw_data,
                v1::capture_handler::get_geo_points_by_capture_id,
                v1::capture_handler::get_geo_layer_by_capture_id,
                v1::capture_handler::get_nmea_by_capture_id,
                v1::capture_handler::get_geo_points_test
            ]
        )
        .mount(
            "/api/v2/cloudnav",
            routes![
                v2::capture_handler::capture_raw_data,
                v2::capture_handler::get_geo_points_by_capture_id,
                v2::capture_handler::get_geo_layer_by_capture_id,
                v2::capture_handler::get_nmea_by_capture_id,
                v2::capture_handler::get_capture_map
            ]
        )
        .mount(
            "/api/v1/clients",
            routes![
                v1::client_handler::get_all_clients,
                v1::client_handler::get_client,
                v1::client_handler::create_client,
                v1::client_handler::update_client,
                v1::client_handler::delete_client
            ]
        )
        .mount(
            "/api/v1/roles",
            routes![
                v1::role_handler::get_all_roles,
                v1::role_handler::get_role,
                v1::role_handler::create_role,
                v1::role_handler::update_role,
                v1::role_handler::delete_role,
                v1::role_handler::get_role_permissions,
                v1::role_handler::create_role_permission,
                v1::role_handler::update_role_permission,
                v1::role_handler::delete_role_permission
            ]
        )
        .mount(
            "/api/v1/users",
            routes![
                v1::user_handler::authenticate_user,
                v1::user_handler::create_user,
                v1::user_handler::get_all_users,
                v1::user_handler::get_user,
                v1::user_handler::reset_password,
                v1::user_handler::update_password,
                v1::user_handler::change_password,
                v1::user_handler::update_user
            ]
        )
        .mount("/api/v1/mqtt", routes![v1::mqtt_handler::mqtt_data])
        .mount("/api/v1/service", v1::service_handler::service_routes())
        .register("/", catcher::user_catchers())
}
