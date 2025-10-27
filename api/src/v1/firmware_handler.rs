use rocket::{ get, put, delete, response::content, post };
use std::path::Path;
use std::{ fs, str };
use domain::models::VersionInfo;
use std::env;
use dotenvy::dotenv;
use rocket::form::Form;
use rocket::fs::TempFile;
use std::collections::HashMap;
use shared::request_guard::AdminGuard;

async fn save_firmware_file(
    base_dir: &str,
    folder_name: &str,
    file: Option<TempFile<'_>>
) -> String {
    let folder_path = Path::new(base_dir).join(folder_name);
    if let Err(e) = fs::create_dir_all(&folder_path) {
        return format!("Failed to create folder '{}': {:?}\n", folder_name, e);
    }
    if let Some(mut file) = file {
        let file_path = folder_path.join("etherWhere_arch_.atm");
        match file.persist_to(file_path).await {
            Ok(_) => format!("Firmware saved successfully in folder '{}'.\n", folder_name),
            Err(e) => format!("Failed to save firmware in folder '{}': {:?}\n", folder_name, e),
        }
    } else {
        format!("No file provided for folder '{}'.\n", folder_name)
    }
}

#[get("/versions-list")]
pub fn list_version() -> content::RawJson<String> {
    dotenv().ok();
    let base_path = Path::new("static/firmware");
    let mut version_list = Vec::new();
    let base_url = env::var("BASE_URL").unwrap_or_else(|_| "http://localhost".to_string());

    if let Ok(entries) = fs::read_dir(base_path) {
        for entry in entries.flatten() {
            let file_name = entry.file_name().into_string().unwrap_or_default();
            let full_path = entry.path();
            if full_path.is_dir() {
                let link = format!(
                    "{}/api/v1/static/firmware/{}/etherWhere_arch_.atm",
                    base_url,
                    file_name
                );
                version_list.push(VersionInfo { version_name: file_name, link });
            }
        }
    }
    content::RawJson(serde_json::to_string(&version_list).unwrap())
}

#[post("/", data = "<data>")]
pub async fn upload_version(
    data: Form<HashMap<&'_ str, TempFile<'_>>>,
    _auth: AdminGuard
) -> String {
    let base_dir = "static/firmware";
    if let Err(e) = fs::create_dir_all(base_dir) {
        return format!("Failed to create base firmware directory: {:?}", e);
    }

    let mut response = String::from("Firmware upload status:\n");
    for (folder_name, file) in data.into_inner() {
        let folder_path = Path::new(base_dir).join(folder_name);
        if folder_path.exists() {
            response.push_str(
                &format!("Folder '{}' already exists. Skipping upload.\n", folder_name)
            );
            continue;
        }
        response.push_str(&save_firmware_file(base_dir, folder_name, Some(file)).await);
    }

    response
}

#[put("/<version>", data = "<data>")]
pub async fn update_version(
    version: String,
    data: Form<TempFile<'_>>,
    _auth: AdminGuard
) -> String {
    let base_dir = "static/firmware";
    if let Err(e) = fs::create_dir_all(base_dir) {
        return format!("Failed to create base firmware directory: {:?}", e);
    }

    let mut response = String::from("Firmware update status:\n");
    response.push_str(&save_firmware_file(base_dir, &version, Some(data.into_inner())).await);

    response
}

#[delete("/<version>")]
pub fn delete_version(version: String, _auth: AdminGuard) -> String {
    let base_dir = "static/firmware"; // Base directory for storing firmware files
    if let Err(e) = fs::create_dir_all(base_dir) {
        return format!("Failed to create base firmware directory: {:?}", e);
    }
    let mut response = String::from("Firmware delete status:\n");
    let folder_path = Path::new(base_dir).join(version.clone());
    if let Err(e) = fs::remove_dir_all(&folder_path) {
        response.push_str(&format!("Failed to delete folder '{}': {:?}\n", version.clone(), e));
    } else {
        response.push_str(&format!("Firmware deleted successfully in folder '{}'.\n", version));
    }

    response
}
