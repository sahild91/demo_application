CREATE EXTENSION IF NOT EXISTS pgcrypto;

CREATE TABLE raw_data (
    raw_id SERIAL PRIMARY KEY,
    captureid VARCHAR(100) UNIQUE NOT NULL, -- Unique reference for the capture
    capture_time TIMESTAMP,
    additional_info JSONB, -- Additional data or metadata in request
    encrypted_data BYTEA, -- Storing binary encrypted data
    created_by VARCHAR(255),
    updated_by VARCHAR(255),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    capturedata JSONB NOT NULL, -- Captured data in JSON format
    captureref VARCHAR(255) NOT NULL, -- Unique reference for the capture
    FOREIGN KEY (captureid) REFERENCES user_capture_mappings(captureid)
);
-- INSERT INTO raw_data (captureref, timestamp, additional_info, encrypted_data, created_by, updated_by)
-- VALUES 
-- ('CAPTURE123', '2024-11-21 07:32:24', '{"info": "sample data"}', decode('68656c6c6f', 'hex'), 'user1', 'user1');
CREATE TABLE mqtt_data (
    _id SERIAL PRIMARY KEY,
    user_id INT NOT NULL,
    session_id INT NOT NULL,
    start_timestamp TIMESTAMP NOT NULL, 
    capture_timestamp TIMESTAMP NOT NULL,
    capture_uuid VARCHAR(100) NOT NULL,
    capture_packet_index INT NOT NULL,
    capture_packet_length INT NOT NULL,
    capture_packet BYTEA NOT NULL,
    additional_info JSONB,
    total_data_length INT NOT NULL,
    dtype VARCHAR(100) NOT NULL,
    dsize INT NOT NULL,
    UNIQUE (capture_timestamp, capture_uuid, capture_packet_index ),
    FOREIGN KEY (user_id) REFERENCES users(user_id),
    FOREIGN KEY (session_id) REFERENCES user_sessions(session_id)
);
CREATE TABLE combined_mqtt_data (
    _id SERIAL PRIMARY KEY,
    user_id INT NOT NULL,
    session_id INT NOT NULL,
    start_timestamp TIMESTAMP NOT NULL,
    capture_uuid VARCHAR(100) NOT NULL,
    data_packet BYTEA NOT NULL,
    additional_info JSONB,
    total_data_length INT NOT NULL,
    dtype VARCHAR(100) NOT NULL,
    dsize INT NOT NULL
);
CREATE OR REPLACE FUNCTION process_mqtt_data()
RETURNS VOID AS $$
DECLARE
    uuid_record RECORD;
    combined_data BYTEA;
    max_packet_index INT;
    total_packets INT;
    received_packets INT;
    captured_additional_info JSONB;
BEGIN
    -- Iterate over unique start_timestamp and capture_uuid pairs
    FOR uuid_record IN 
        SELECT 
            start_timestamp, 
            capture_uuid,
            user_id,
            session_id,
            total_data_length,
            dtype,
            dsize
        FROM mqtt_data
        GROUP BY start_timestamp, capture_uuid, user_id, session_id, total_data_length, dtype, dsize
    LOOP
        -- Find the maximum packet index for the current UUID and timestamp
        max_packet_index := (
            SELECT SUM(capture_packet_length)
            FROM mqtt_data
            WHERE start_timestamp = uuid_record.start_timestamp
              AND capture_uuid = uuid_record.capture_uuid
        );

        -- Count the total packets expected based on the maximum packet index
        total_packets := max_packet_index;

        -- Count the number of packets actually received
        received_packets := (
            SELECT MAX(total_data_length)
            FROM mqtt_data
            WHERE start_timestamp = uuid_record.start_timestamp
              AND capture_uuid = uuid_record.capture_uuid
        );

        -- If all packets have been received
        IF received_packets = total_packets THEN
            captured_additional_info := (
                SELECT additional_info 
                FROM mqtt_data 
                WHERE start_timestamp = uuid_record.start_timestamp 
                  AND capture_uuid = uuid_record.capture_uuid 
                  AND additional_info IS NOT NULL 
                ORDER BY capture_packet_index
                LIMIT 1
            );

            -- Combine packets in order
            combined_data := (
                SELECT STRING_AGG(capture_packet, '' ORDER BY capture_packet_index)
                FROM mqtt_data
                WHERE start_timestamp = uuid_record.start_timestamp
                  AND capture_uuid = uuid_record.capture_uuid
            );

            -- Insert into combined_mqtt_data
            INSERT INTO combined_mqtt_data (
                user_id, 
                session_id, 
                start_timestamp, 
                capture_uuid, 
                data_packet, 
                additional_info, 
                total_data_length, 
                dtype, 
                dsize
            )
            VALUES (
                uuid_record.user_id, 
                uuid_record.session_id, 
                uuid_record.start_timestamp, 
                uuid_record.capture_uuid, 
                combined_data, 
                captured_additional_info , 
                uuid_record.total_data_length, 
                uuid_record.dtype, 
                uuid_record.dsize
            );

            -- Delete processed records from mqtt_data
            DELETE FROM mqtt_data
            WHERE start_timestamp = uuid_record.start_timestamp
              AND capture_uuid = uuid_record.capture_uuid;
        END IF;
    END LOOP;
END;
$$ LANGUAGE plpgsql;
CREATE OR REPLACE FUNCTION trigger_process_mqtt_data()
RETURNS TRIGGER AS $$
BEGIN
    PERFORM process_mqtt_data();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER after_mqtt_data_insert
AFTER INSERT ON mqtt_data
FOR EACH ROW
EXECUTE FUNCTION trigger_process_mqtt_data();

CREATE OR REPLACE FUNCTION trg_insert_user_capture_mapping()
RETURNS TRIGGER AS $$
BEGIN
    -- Check if the corresponding captureref already exists in user_capture_mappings
    IF NOT EXISTS (
        SELECT 1 
        FROM user_capture_mappings 
        WHERE captureref = NEW.capture_uuid
    ) THEN
        -- Insert a new mapping if it does not exist
        INSERT INTO user_capture_mappings (user_id, session_id, captureref, created_by, updated_by)
        VALUES (NEW.user_id, NEW.session_id, NEW.capture_uuid, 'trigger', 'trigger');
    END IF;

    -- Allow the insert to proceed
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Update the trigger function to delete the entry after processing
CREATE OR REPLACE FUNCTION trg_process_combined_mqtt_data()
RETURNS TRIGGER AS $$
DECLARE
    hash_id TEXT;
    data_column JSONB;
    decoded_data TEXT;
BEGIN
       hash_id := encode(digest(now()::text || random()::text, 'sha256'::text), 'hex');
    -- Step 1: Insert into user_capture_mappings if the captureref doesn't exist
    IF NOT EXISTS (
        SELECT 1 
        FROM user_capture_mappings 
        WHERE captureid = hash_id
    ) THEN
        INSERT INTO user_capture_mappings (user_id, session_id, captureid, captureref, created_by, updated_by)
        VALUES (NEW.user_id, NEW.session_id, hash_id, NEW.capture_uuid, 'trigger', 'trigger');
    END IF;
     -- Decode the BYTEA data_packet into a string
    decoded_data := convert_from(NEW.data_packet, 'UTF8');  -- Assumes the data is UTF-8 encoded text

    -- Build JSON structure for data_column
    data_column := jsonb_build_object(
        '__ndarray__', decoded_data,
        'dtype', NEW.dtype,
        'shape', jsonb_build_array(NEW.dsize)
    );
    -- Step 2: Insert into raw_data
    INSERT INTO raw_data (captureref, captureid, capture_time, additional_info, capturedata, created_by, updated_by)
    VALUES (
        NEW.capture_uuid,           -- Map capture_uuid to captureref
        hash_id,                -- Map hash_id to captureid
        NEW.start_timestamp,        -- Map start_timestamp to timestamp
        NEW.additional_info,        -- Map additional_info to additional_info
        data_column,            -- Map data_packet to encrypted_data
        'trigger',                  -- Default value for created_by
        'trigger'                   -- Default value for updated_by
    );

    -- Step 3: Delete the processed entry from combined_mqtt_data
    DELETE FROM combined_mqtt_data WHERE _id = NEW._id;
    -- step 4: NOtify the channel
    PERFORM pg_catalog.pg_notify('cloudnav', hash_id);
    -- Allow the trigger to complete
    RETURN NULL; -- Return NULL to stop the default INSERT behavior
END;
$$ LANGUAGE plpgsql;

-- Recreate the trigger to use the updated function
DROP TRIGGER IF EXISTS trg_on_combined_mqtt_data_insert ON combined_mqtt_data;
CREATE TRIGGER trg_on_combined_mqtt_data_insert
AFTER INSERT ON combined_mqtt_data
FOR EACH ROW
EXECUTE FUNCTION trg_process_combined_mqtt_data();