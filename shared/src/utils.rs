use std::time::{ SystemTime, UNIX_EPOCH };
use rand::{ self, Rng };
use rocket::form;
use std::fs::File;
use std::process::Command;
use std::fs;
use std::str;
use std::io::{ self, BufRead };
use md5;
use serde_json::Value;
use dotenvy::dotenv;
use std::env;
use rsa::{ RsaPublicKey, RsaPrivateKey, pkcs8::DecodePrivateKey, pkcs8::DecodePublicKey, Oaep };
use sha2::Sha256;
use rand::rngs::OsRng;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use jsonwebtoken::{ decode, encode, DecodingKey, EncodingKey, Header, Validation };
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::any::{ Any, TypeId };
use domain::models::*;
use crate::request_guard::PermissionGuard;
use lettre::{ Message, SmtpTransport, Transport };
use lettre::transport::smtp::authentication::Credentials;

// ANSI color codes
const NONE: &str = "\x1b[0m";
const RED: &str = "\x1b[0;31m";
const CYAN: &str = "\x1b[0;36m";

pub fn encrypt<T: Serialize + Any>(my_claims: T) -> Result<String, String> {
    dotenv().ok();
    let key = env::var("SECRET_KEY").expect("SECRET_KEY must be set.");

    let encoding_key = EncodingKey::from_secret(key.as_ref());

    let token = encode(&Header::default(), &my_claims, &encoding_key);
    match token {
        Ok(t) => Ok(t),
        Err(e) => Err(e.to_string()),
    }
}
pub fn decrypt<T: DeserializeOwned + Any>(token: &str) -> Result<T, String> {
    dotenv().ok();
    let key = if TypeId::of::<T>() == TypeId::of::<NewUser>() {
        env::var("SECRET_KEY").expect("SECRET_KEY must be set.")
    } else {
        env::var("SECRET_KEY").expect("SECRET_KEY must be set.")
    };
    let decoding_key = DecodingKey::from_secret(key.as_ref());

    let mut validation = Validation::default();
    validation.set_required_spec_claims(&[""]);
    let token_data = decode::<T>(token, &decoding_key, &validation);
    match token_data {
        Ok(t) => Ok(t.claims),
        Err(e) => Err(e.to_string()),
    }
}

pub fn encrypt_password(password: &str) -> String {
    dotenv().ok();
    let public_key_pem = env::var("PUBLIC_KEY").expect("PUBLIC_KEY must be set.");
    let public_key = RsaPublicKey::from_public_key_pem(&public_key_pem).expect(
        "Failed to parse public key"
    );
    let mut rng = OsRng;
    let padding = Oaep::new::<Sha256>();
    let encrypted_bytes = public_key
        .encrypt(&mut rng, padding, password.as_bytes())
        .expect("Failed to encrypt");
    STANDARD.encode(encrypted_bytes)
}
pub fn decrypt_password(encrypted_password: &str) -> Result<String, ()> {
    dotenv().ok();
    let private_key_pem = env::var("PRIVATE_KEY").map_err(|_| ())?;
    let private_key = RsaPrivateKey::from_pkcs8_pem(&private_key_pem).map_err(|_| ())?;
    let encrypted_bytes = STANDARD.decode(encrypted_password).map_err(|_| ())?;
    let padding = Oaep::new::<Sha256>();
    let decrypted_bytes = private_key.decrypt(padding, &encrypted_bytes).map_err(|_| ())?;
    let decrypted_password = str::from_utf8(&decrypted_bytes).map_err(|_| ())?;
    Ok(decrypted_password.to_string())
}

pub fn save_bin_file_with_hash(data: Vec<u8>) -> Result<String, String> {
    // Generate current time in seconds since UNIX_EPOCH
    let start = SystemTime::now();
    let since_the_epoch = start.duration_since(UNIX_EPOCH).expect("Time went backwards");
    let time = since_the_epoch.as_secs();

    // Generate a random salt
    let salt: u32 = rand::thread_rng().gen();

    // Concatenate time, data, and salt
    let mut combined = Vec::new();
    combined.extend_from_slice(&time.to_be_bytes());
    combined.extend_from_slice(&data);
    combined.extend_from_slice(&salt.to_be_bytes());

    // Compute the MD5 hash
    let hash = format!("{:x}", md5::compute(combined));

    // Ensure the 'dump' folder exists
    let dump_folder = "dump";
    fs::create_dir_all(dump_folder).map_err(|e| format!("Error creating dump folder: {:?}", e))?;

    // Write the data to a file with the hash as the filename in the 'dump' folder
    let file_path = format!("{}/{}.bin", dump_folder, hash);
    match fs::write(&file_path, data) {
        Ok(_) => Ok(hash),
        Err(e) => Err(format!("Error writing to file: {:?}", e)),
    }
}
pub fn generate_capture_ref(
    data: Value,
    is_file_generation_enabled: bool
) -> Result<String, String> {
    // Generate current time in seconds since UNIX_EPOCH
    let start = SystemTime::now();
    let since_the_epoch = start.duration_since(UNIX_EPOCH).expect("Time went backwards");
    let time = since_the_epoch.as_secs();

    // Generate a random salt
    let salt: u32 = rand::thread_rng().gen();

    // Concatenate time, data, and salt
    let mut combined = Vec::new();
    combined.extend_from_slice(&time.to_be_bytes());
    combined.extend_from_slice(&salt.to_be_bytes());

    // Compute the MD5 hash
    let hash = format!("{:x}", md5::compute(combined));
    // Return the hash if file generation is disabled
    if !is_file_generation_enabled {
        return Ok(hash);
    }
    // Ensure the 'dump' folder exists
    let dump_folder = "dump";
    fs::create_dir_all(dump_folder).map_err(|e| format!("Error creating dump folder: {:?}", e))?;

    // Write the data to a file with the hash as the filename in the 'dump' folder
    let file_path = format!("{}/{}.json", dump_folder, hash);
    // save the data to a file as json
    let json_data = serde_json::to_string(&data).unwrap();
    match fs::write(&file_path, json_data) {
        Ok(_) => Ok(hash),
        Err(e) => Err(format!("Error writing to file: {:?}", e)),
    }
}
pub fn generate_capture_ref_v2() -> Result<String, String> {
    // Generate current time in seconds since UNIX_EPOCH
    let start = SystemTime::now();
    let since_the_epoch = start.duration_since(UNIX_EPOCH).expect("Time went backwards");
    let time = since_the_epoch.as_secs();

    // Generate a random salt
    let salt: u32 = rand::thread_rng().gen();

    // Concatenate time, data, and salt
    let mut combined = Vec::new();
    combined.extend_from_slice(&time.to_be_bytes());
    combined.extend_from_slice(&salt.to_be_bytes());

    // Compute the MD5 hash
    let hash = format!("{:x}", md5::compute(combined));

    // Return the hash
    Ok(hash)
}
pub fn run_shell_script_v2(capture_ref: &str) {
    let output = Command::new("bash")
        .arg("jsoncloudnav.sh")
        .arg(capture_ref)
        .output()
        .expect("Failed to execute command");
    if output.status.success() {
        println!("{}Position computed successfully!{}", CYAN, NONE);
    } else {
        println!("{}Failed to compute position!{}", RED, NONE);
    }
}
pub fn run_shell_script(file_name: &str) {
    // Run the cloudnav bash script with new file as argument
    let output = Command::new("bash")
        .arg("jsoncloudnav.sh")
        .arg(file_name)
        .output()
        .expect("Failed to execute command");

    println!("Output: {}", str::from_utf8(&output.stdout).unwrap());

    // Read the output file and return the data if no error while running the script
    if output.status.success() {
        // Read the .nmea.geojson file
        let nmea_file = format!("{}.bin.nmea.geojson", file_name);
        if fs::metadata(&nmea_file).is_ok() {
            println!("{}Position computed successfully!{}", CYAN, NONE);
        } else {
            println!("{}Failed to compute position!{}", RED, NONE);
        }
    } else {
        println!("{}Failed to fetch ephemeris!{}", RED, NONE);
    }
}
pub fn get_file_data(file_name: &str) -> Result<String, String> {
    //read the file and return the data
    if fs::metadata(&file_name).is_ok() {
        let file = File::open(&file_name).map_err(|e| format!("Failed to open file: {:?}", e))?;
        let reader = io::BufReader::new(file);

        // Collect lines starting with $GNRMC or $GNGGA
        let lines: Vec<String> = reader
            .lines()
            .filter_map(|line| line.ok())
            .collect();

        Ok(lines.join("\n"))
    } else {
        Err(format!("Failed to read file: {}", file_name))
    }
}
pub fn convert_geojson_to_layer(data: String, layer_level: i32) -> Result<String, String> {
    //check if the data is in geojson format
    let geojson: serde_json::Value = serde_json
        ::from_str(&data)
        .map_err(|e| format!("Error parsing geojson data: {:?}", e))?;
    let coordinates = geojson["coordinates"].as_array().ok_or("Error parsing coordinates")?;
    //check if the layer level is valid
    if layer_level < 0 || layer_level >= (coordinates.len() as i32) {
        return Err("Invalid layer level".to_string());
    }
    //get the layer data
    let layer_data = coordinates[layer_level as usize].to_string();
    Ok(layer_data)
}
pub fn check_get_permission(permissions: &PermissionGuard, table_name: &str) -> bool {
    for permission in &permissions.permissions {
        if
            permission.table_name == table_name &&
            (permissions.role_id == 1 || permission.is_global)
        {
            if permission.can_read {
                return true;
            }
        }
    }
    false
}
pub fn mail_sender(to_mail: &str, subject: &str, body: &str) -> Result<String, String> {
    dotenv().ok();
    let mail_username = env::var("MAIL_USER").expect("MAIL_USER must be set.");
    let mail_password = env::var("MAIL_PASS").expect("MAIL_PASS must be set.");
    let mail_service = env::var("MAIL_SERVICE").expect("MAIL_SERVICE must be set.");
    // Define the email
    let email = Message::builder()
        .from(mail_username.parse().unwrap())
        .to(to_mail.parse().unwrap())
        .subject(subject)
        .body(String::from(body))
        .unwrap();
    // Configure the SMTP credentials
    let creds = Credentials::new(mail_username.to_string(), mail_password.to_string());

    // Create the mailer
    let mailer = SmtpTransport::relay(&mail_service).unwrap().credentials(creds).build();

    // Send the email
    match mailer.send(&email) {
        Ok(_) => Ok("Email sent successfully!".to_string()),
        Err(e) => Err(format!("Could not send email: {:?}", e)),
    }
}

pub fn send_register_email(user: &User) {
    dotenv().ok();
    if user.email.is_none() {
        return;
    }
    let key = env::var("SECRET_KEY").expect("SECRET_KEY must be set.");
    let domain = env::var("DOMAIN").expect("DOMAIN must be set.");
    let header = Header::default();

    let token = encode(&header, user, &EncodingKey::from_secret(key.as_ref())).unwrap();
    let verify_link = format!("{}/api/v1/users/auth?token={}", domain, token);
    let to_mail = format!("User <{}>", user.email.as_ref().unwrap_or(&"".to_string()));
    let subject = "Etherwhere Signup Verification";
    let body = format!(
        "Hello {},\n\n\
        You have been added to Etherwhere.Please click the link below to verify your email address:\n\n\
        {}\n\n\
        If you did not sign up for Etherwhere, please ignore this email.\n\n\
        Best regards,\n\
        Etherwhere Team",
        user.user_name,
        verify_link
    );
    let res = mail_sender(&to_mail, &subject, body.as_str());
    match res {
        Ok(_) => println!("Email sent successfully!"),
        Err(e) => println!("Could not send email: {:?}", e),
    }
}
pub fn generate_otp() -> i32 {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let otp = rng.gen_range(100000..999999);
    return otp;
}

pub fn verify_password(old_password: &str, password: &str) -> bool {
    let decrypted_password = decrypt_password(password);
    match decrypted_password {
        Ok(decrypted) => {
            if old_password == decrypted {
                return true;
            }
            return false;
        }
        Err(_) => {
            println!("Error decrypting password");
            return false;
        }
    }
}
