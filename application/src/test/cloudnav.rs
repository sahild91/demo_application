use std::fs::File;
use std::io::Write;
use std::process::Command;
use std::path::Path;
use std::fs;
use std::str;
use std::io::{ self, BufRead };
use domain::models::ColoudNavCapture;

const GPS_EPH_FILE: &str = "eph_listGPS_CNAV.csv";
const GLO_EPH_FILE: &str = "eph_listGLO_CNAV.csv";
const PYTHON: &str = "python3";
const CL_EPH_GET: &str = "eph.py";

// ANSI color codes
const NONE: &str = "\x1b[0m";
const RED: &str = "\x1b[0;31m";
const CYAN: &str = "\x1b[0;36m";

pub fn process_cloudnav_data(data: Vec<u8>) {
    //write data to a file
    let file_path = Path::new("temp.bin");
    match File::create(&file_path) {
        Ok(mut file) => {
            match file.write_all(&data) {
                Ok(_) => {
                    let output = Command::new(
                        "/home/inlinnode/EtherWhere-CloudNav-APIs/cloudnav/cloudnav"
                    )
                        .arg("-m")
                        .arg(file_path)
                        .arg(
                            "/home/inlinnode/EtherWhere-CloudNav-APIs/cloudnav/dump/eph_listGPS_CNAV.csv"
                        )
                        .arg(
                            "/home/inlinnode/EtherWhere-CloudNav-APIs/cloudnav/dump/eph_listGLO_CNAV.csv"
                        )
                        .output();

                    match output {
                        Ok(output) => {
                            if !output.stdout.is_empty() {
                                println!("Output: {}", str::from_utf8(&output.stdout).unwrap());
                            }
                            if !output.stderr.is_empty() {
                                eprintln!("Error: {}", str::from_utf8(&output.stderr).unwrap());
                            }
                        }
                        Err(e) => {
                            println!("Error running cloudnav process: {:?}", e);
                        }
                    }
                }
                Err(e) => println!("Error writing to file: {:?}", e),
            }
        }
        Err(e) => println!("Error creating file: {:?}", e),
    }
}

pub fn compute_nav(data: Vec<u8>) -> Result<String, String> {
    // Remove existing files
    let _ = fs::remove_file(GPS_EPH_FILE);
    let _ = fs::remove_file(GLO_EPH_FILE);

    let file_name = "temp.bin";
    let file_path = Path::new(file_name);

    // Create and write to the temporary file
    File::create(&file_path)
        .and_then(|mut file| file.write_all(&data))
        .map_err(|e| format!("Error writing to file: {:?}", e))?;

    // Fetch ephemeris data
    println!("{}Fetching ephemeris ... {}", NONE, NONE);
    let output = Command::new(PYTHON)
        .arg(CL_EPH_GET)
        .arg("-bin")
        .arg(file_path)
        .output()
        .map_err(|e| format!("Failed to execute command: {:?}", e))?;
    fs
        ::write(format!("{}_cloudnav.log", file_name), &output.stdout)
        .map_err(|e| format!("Unable to write log file: {:?}", e))?;

    if fs::metadata(GPS_EPH_FILE).is_ok() && fs::metadata(GLO_EPH_FILE).is_ok() {
        println!("{}done{}", CYAN, NONE);

        // Rename files
        fs
            ::rename(GPS_EPH_FILE, format!("{}_eph_GPS.csv", file_name))
            .map_err(|e| format!("Failed to rename GPS file: {:?}", e))?;
        fs
            ::rename(GLO_EPH_FILE, format!("{}_eph_GLO.csv", file_name))
            .map_err(|e| format!("Failed to rename GLO file: {:?}", e))?;

        // Run cloudnav command
        let cloudnav_output = Command::new("./cloudnav")
            .arg("-m")
            .arg(file_path)
            .arg(format!("{}_eph_GPS.csv", file_name))
            .arg(format!("{}_eph_GLO.csv", file_name))
            .output()
            .map_err(|e| format!("Failed to execute cloudnav command: {:?}", e))?;
        fs
            ::write(format!("{}_cloudnav.log", file_name), &cloudnav_output.stdout)
            .map_err(|e| format!("Unable to write log file: {:?}", e))?;

        let nmea_file = format!("{}.nmea", file_name);
        if fs::metadata(&nmea_file).is_ok() {
            let file = File::open(&nmea_file).map_err(|e|
                format!("Failed to open NMEA file: {:?}", e)
            )?;
            let reader = io::BufReader::new(file);

            // Collect lines starting with $GNRMC or $GNGGA
            let lines: Vec<String> = reader
                .lines()
                .filter_map(|line| line.ok())
                .filter(|line| (line.starts_with("$GNRMC") || line.starts_with("$GNGGA")))
                .collect();

            println!("{}Position computed successfully!{}", CYAN, NONE);
            Ok(lines.join("\n"))
        } else {
            Err(format!("{}Failed to compute position!{}", RED, NONE))
        }
    } else {
        Err(format!("{}Failed to fetch ephemeris!{}", RED, NONE))
    }
}
pub fn compute_nav_v2(data: ColoudNavCapture) -> Result<String, String> {
    // save the data to a file as json
    let file_name = "temp.json";
    let file_path = Path::new(file_name);
    let data = serde_json::to_string(&data).unwrap();
    File::create(&file_path)
        .and_then(|mut file| file.write_all(data.as_bytes()))
        .map_err(|e| format!("Error writing to file: {:?}", e))?;
    //run the cloudnav bash script with new file as argument
    let output = Command::new("bash")
        .arg("jsoncloudnav.sh")
        .arg(file_name)
        .output()
        .map_err(|e| format!("Failed to execute command: {:?}", e))?;
    println!("Output: {}", str::from_utf8(&output.stdout).unwrap());
    //read the output file and return the data if no error while running the scirpt
    if output.status.success() {
        //read the .nmea.geojson file
        let nmea_file = format!("{}.bin.nmea.geojson", file_name);
        if fs::metadata(&nmea_file).is_ok() {
            let file = File::open(&nmea_file).map_err(|e|
                format!("Failed to open NMEA file: {:?}", e)
            )?;
            let reader = io::BufReader::new(file);

            // Collect lines starting with $GNRMC or $GNGGA
            let lines: Vec<String> = reader
                .lines()
                .filter_map(|line| line.ok())
                .collect();

            println!("{}Position computed successfully!{}", CYAN, NONE);
            Ok(lines.join("\n"))
        } else {
            Err(format!("{}Failed to compute position!{}", RED, NONE))
        }
    } else {
        Err(format!("{}Failed to fetch ephemeris!{}", RED, NONE))
    }
}

pub fn run_script(data: ColoudNavCapture) -> Result<String, String> {
    // save the data to a file as json
    let file_name = "temp.json";
    let file_path = Path::new(file_name);
    let data = serde_json::to_string(&data).unwrap();
    File::create(&file_path)
        .and_then(|mut file| file.write_all(data.as_bytes()))
        .map_err(|e| format!("Error writing to file: {:?}", e))?;
    //run the cloudnav bash script with new file as argument
    let output = Command::new("bash")
        .arg("jsoncloudnav.sh")
        .arg(file_name)
        .output()
        .map_err(|e| format!("Failed to execute command: {:?}", e))?;
    println!("Output: {}", str::from_utf8(&output.stdout).unwrap());
    //read the output file and return the data if no error while running the scirpt
    if output.status.success() {
        //read the .nmea.geojson file
        let nmea_file = format!("{}.bin.nmea.geojson", file_name);
        if fs::metadata(&nmea_file).is_ok() {
            let file = File::open(&nmea_file).map_err(|e|
                format!("Failed to open NMEA file: {:?}", e)
            )?;
            let reader = io::BufReader::new(file);

            // Collect lines starting with $GNRMC or $GNGGA
            let lines: Vec<String> = reader
                .lines()
                .filter_map(|line| line.ok())
                .collect();

            println!("{}Position computed successfully!{}", CYAN, NONE);
            Ok(lines.join("\n"))
        } else {
            Err(format!("{}Failed to compute position!{}", RED, NONE))
        }
    } else {
        Err(format!("{}Failed to fetch ephemeris!{}", RED, NONE))
    }
}
