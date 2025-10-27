use rocket::request::{ self, FromRequest, Request };
use rocket::http::Status;
use rocket::outcome::Outcome;
use domain::models::JWTPayload;
use std::env;
use jsonwebtoken::{ decode, DecodingKey, Validation };
use dotenv::dotenv;
use domain::models::{ UserSession, Permission };
use infrastructure::establish_connection;
use diesel::sql_query;
use diesel::prelude::*;
use crate::utils;
use tokio::spawn;
pub struct AdminGuard {
    pub user_id: i32,
}
pub struct AuthGuard {
    pub user_id: i32,
    pub session_id: i32,
    pub access_handle: tokio::task::JoinHandle<bool>,
}

pub struct PermissionGuard {
    pub user_id: i32,
    pub client_id: i32,
    pub role_id: i32,
    pub permissions: Vec<Permission>,
}

async fn check_if_session_exp(seesion_token: String, session_id: i32) -> bool {
    let conn = &mut establish_connection();
    let query = format!(
        "SELECT * FROM user_sessions WHERE session_id = '{}' AND session_token = '{}' ",
        session_id,
        seesion_token
    );
    match sql_query(query).load::<UserSession>(conn) {
        Ok(session) => {
            if session.len() > 0 {
                if session[0].exp_time > chrono::Utc::now().naive_utc() { true } else { false }
            } else {
                false
            }
        }
        Err(_) => false,
    }
}
#[rocket::async_trait]
impl<'r> FromRequest<'r> for AuthGuard {
    type Error = ();
    async fn from_request(request: &'r Request<'_>) -> request::Outcome<Self, Self::Error> {
        dotenv().ok();
        let auth_header = request.headers().get_one("Authorization");
        match auth_header {
            Some(auth_value) => {
                let token = auth_value.trim_start_matches("Bearer ");
                match utils::decrypt::<JWTPayload>(token) {
                    Ok(t) => {
                        let handle = spawn(check_if_session_exp(t.session_token, t.session_id));
                        Outcome::Success(AuthGuard {
                            user_id: t.user_id,
                            session_id: t.session_id,
                            access_handle: handle,
                        })
                    }
                    Err(e) => {
                        println!("Error: {:?}", e);
                        Outcome::Error((Status::Unauthorized, ()))
                    }
                }
            }
            None => Outcome::Error((Status::Unauthorized, ())),
        }
    }
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for AdminGuard {
    type Error = ();

    async fn from_request(request: &'r Request<'_>) -> request::Outcome<Self, ()> {
        // Load the token from .env
        dotenv().ok();
        let key = env::var("SECRET_KEY").expect("SECRET_KEY must be set.");

        // Extract token from Authorization header
        let auth_header = request.headers().get_one("Authorization");

        if let Some(auth_value) = auth_header {
            // Remove 'Bearer ' prefix if present
            let token = auth_value.trim_start_matches("Bearer ").to_string();
            let decoding_key = DecodingKey::from_secret(key.as_ref());
            let mut validation = Validation::default();
            validation.set_required_spec_claims(&[""]);
            let token_data = decode::<JWTPayload>(&token, &decoding_key, &validation);
            match token_data {
                Ok(token_data) => {
                    if token_data.claims.role_id != 1 {
                        return Outcome::Error((Status::Unauthorized, ()));
                    }
                    return Outcome::Success(AdminGuard { user_id: token_data.claims.user_id });
                }
                Err(e) => {
                    println!("error :{}", e);
                    return Outcome::Error((Status::Unauthorized, ()));
                }
            }
        }
        // If token doesn't match or is missing, return Unauthorized
        Outcome::Error((Status::Unauthorized, ()))
    }
}
#[rocket::async_trait]
impl<'r> FromRequest<'r> for PermissionGuard {
    type Error = ();

    async fn from_request(request: &'r Request<'_>) -> request::Outcome<Self, ()> {
        // Load the token from .env
        dotenv().ok();
        let key = env::var("SECRET_KEY").expect("SECRET_KEY must be set.");

        // Extract token from Authorization header
        let auth_header = request.headers().get_one("Authorization");

        if let Some(auth_value) = auth_header {
            // Remove 'Bearer ' prefix if present
            let token = auth_value.trim_start_matches("Bearer ").to_string();
            let decoding_key = DecodingKey::from_secret(key.as_ref());
            let mut validation = Validation::default();
            validation.set_required_spec_claims(&[""]);
            let token_data = decode::<JWTPayload>(&token, &decoding_key, &validation);
            match token_data {
                Ok(token_data) => {
                    let conn = &mut establish_connection();
                    let query = format!(
                        "SELECT * FROM permissions WHERE role_id = {}",
                        token_data.claims.role_id
                    );
                    match sql_query(query).load::<Permission>(conn) {
                        Ok(permissions) => {
                            return Outcome::Success(PermissionGuard {
                                user_id: token_data.claims.user_id,
                                role_id: token_data.claims.role_id,
                                client_id: token_data.claims.client_id,
                                permissions,
                            });
                        }
                        Err(e) => {
                            println!("enter here {}", e);
                            return Outcome::Error((Status::Unauthorized, ()));
                        }
                    }
                }
                Err(e) => {
                    println!("error :{}", e);
                    return Outcome::Error((Status::Unauthorized, ()));
                }
            }
        }
        // If token doesn't match or is missing, return Unauthorized
        Outcome::Error((Status::Unauthorized, ()))
    }
}
