-- Your SQL goes here
CREATE TABLE processed_data (
    data_id SERIAL PRIMARY KEY,
    captureid VARCHAR(100) UNIQUE NOT NULL, -- mac adress of the device
    captureref VARCHAR(255) , -- mac adress of the device
    capture_time TIMESTAMP NOT NULL, -- Timestamp of the capture
    layer0_data JSONB, -- Processed Layer0 data
    geojson_data JSONB, -- Processed GeoJSON data
    nmea_data TEXT, -- Processed NMEA data
    additional_info JSONB, -- Additional processed data or metadata
    stdout TEXT, -- Logs errors encountered during processing, if any
    created_by VARCHAR(255),
    updated_by VARCHAR(255),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (captureid) REFERENCES user_capture_mappings(captureid)
);
