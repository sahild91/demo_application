// @generated automatically by Diesel CLI.

diesel::table! {
    clients (client_id) {
        client_id -> Int4,
        #[max_length = 50]
        org_id -> Varchar,
        #[max_length = 255]
        client_name -> Varchar,
        #[max_length = 255]
        api_endpoint -> Nullable<Varchar>,
        encryption_key -> Nullable<Bytea>,
        #[max_length = 255]
        created_by -> Nullable<Varchar>,
        #[max_length = 255]
        updated_by -> Nullable<Varchar>,
        created_at -> Nullable<Timestamp>,
        updated_at -> Nullable<Timestamp>,
    }
}

diesel::table! {
    combined_mqtt_data (_id) {
        _id -> Int4,
        user_id -> Int4,
        session_id -> Int4,
        start_timestamp -> Timestamp,
        #[max_length = 100]
        capture_uuid -> Varchar,
        data_packet -> Bytea,
        additional_info -> Nullable<Jsonb>,
        total_data_length -> Int4,
        #[max_length = 100]
        dtype -> Varchar,
        dsize -> Int4,
    }
}

diesel::table! {
    mqtt_data (_id) {
        _id -> Int4,
        user_id -> Int4,
        session_id -> Int4,
        start_timestamp -> Timestamp,
        capture_timestamp -> Timestamp,
        #[max_length = 100]
        capture_uuid -> Varchar,
        capture_packet_index -> Int4,
        capture_packet_length -> Int4,
        capture_packet -> Bytea,
        additional_info -> Nullable<Jsonb>,
        total_data_length -> Int4,
        #[max_length = 100]
        dtype -> Varchar,
        dsize -> Int4,
    }
}

diesel::table! {
    otps (_id) {
        _id -> Int4,
        #[max_length = 255]
        user_email -> Nullable<Varchar>,
        verification_code -> Int4,
        created_on -> Nullable<Timestamp>,
        is_password_reset -> Bool,
        attempts -> Nullable<Int4>,
        last_attempt_on -> Nullable<Timestamp>,
    }
}

diesel::table! {
    permissions (_id) {
        _id -> Int4,
        role_id -> Int4,
        table_name -> Text,
        can_insert -> Bool,
        can_update -> Bool,
        can_delete -> Bool,
        can_read -> Bool,
        is_global -> Bool,
        created_at -> Nullable<Timestamp>,
        updated_at -> Nullable<Timestamp>,
    }
}

diesel::table! {
    processed_data (data_id) {
        data_id -> Int4,
        #[max_length = 100]
        captureid -> Varchar,
        #[max_length = 255]
        captureref -> Nullable<Varchar>,
        capture_time -> Timestamp,
        layer0_data -> Nullable<Jsonb>,
        geojson_data -> Nullable<Jsonb>,
        nmea_data -> Nullable<Text>,
        additional_info -> Nullable<Jsonb>,
        stdout -> Nullable<Text>,
        #[max_length = 255]
        created_by -> Nullable<Varchar>,
        #[max_length = 255]
        updated_by -> Nullable<Varchar>,
        created_at -> Nullable<Timestamp>,
        updated_at -> Nullable<Timestamp>,
    }
}

diesel::table! {
    raw_data (raw_id) {
        raw_id -> Int4,
        #[max_length = 100]
        captureid -> Varchar,
        capture_time -> Nullable<Timestamp>,
        additional_info -> Nullable<Jsonb>,
        encrypted_data -> Nullable<Bytea>,
        #[max_length = 255]
        created_by -> Nullable<Varchar>,
        #[max_length = 255]
        updated_by -> Nullable<Varchar>,
        created_at -> Nullable<Timestamp>,
        updated_at -> Nullable<Timestamp>,
        capturedata -> Jsonb,
        #[max_length = 255]
        captureref -> Varchar,
    }
}

diesel::table! {
    roles (role_id) {
        role_id -> Int4,
        #[max_length = 50]
        role_name -> Varchar,
        #[max_length = 255]
        created_by -> Nullable<Varchar>,
        #[max_length = 255]
        updated_by -> Nullable<Varchar>,
        created_at -> Nullable<Timestamp>,
        updated_at -> Nullable<Timestamp>,
    }
}

diesel::table! {
    service_requests (_id) {
        _id -> Int4,
        client_id -> Int4,
        user_id -> Int4,
        #[max_length = 50]
        request_type -> Varchar,
        description -> Nullable<Text>,
        #[max_length = 20]
        status -> Varchar,
        created_at -> Timestamp,
        updated_at -> Timestamp,
    }
}

diesel::table! {
    tests (_id) {
        _id -> Int4,
        capturedatetime -> Timestamp,
        captureref -> Int4,
        capturedata -> Bytea,
    }
}

diesel::table! {
    user_capture_mappings (_id) {
        _id -> Int4,
        user_id -> Int4,
        session_id -> Int4,
        #[max_length = 100]
        captureid -> Varchar,
        #[max_length = 255]
        captureref -> Varchar,
        capture_time -> Nullable<Timestamp>,
        #[max_length = 255]
        created_by -> Nullable<Varchar>,
        #[max_length = 255]
        updated_by -> Nullable<Varchar>,
        created_at -> Nullable<Timestamp>,
        updated_at -> Nullable<Timestamp>,
    }
}

diesel::table! {
    user_sessions (session_id) {
        session_id -> Int4,
        user_id -> Int4,
        #[max_length = 255]
        session_token -> Varchar,
        exp_time -> Timestamp,
        login_time -> Nullable<Timestamp>,
        logout_time -> Nullable<Timestamp>,
    }
}

diesel::table! {
    users (user_id) {
        user_id -> Int4,
        client_id -> Int4,
        mqtt_enabled -> Bool,
        #[max_length = 255]
        email -> Nullable<Varchar>,
        #[max_length = 255]
        user_name -> Varchar,
        #[max_length = 512]
        password_hash -> Varchar,
        role_id -> Int4,
        first_login -> Bool,
        created_by -> Nullable<Int4>,
        updated_by -> Nullable<Int4>,
        created_at -> Nullable<Timestamp>,
        updated_at -> Nullable<Timestamp>,
    }
}

diesel::joinable!(mqtt_data -> user_sessions (session_id));
diesel::joinable!(mqtt_data -> users (user_id));
diesel::joinable!(permissions -> roles (role_id));
diesel::joinable!(service_requests -> clients (client_id));
diesel::joinable!(service_requests -> users (user_id));
diesel::joinable!(user_capture_mappings -> user_sessions (session_id));
diesel::joinable!(user_capture_mappings -> users (user_id));
diesel::joinable!(user_sessions -> users (user_id));
diesel::joinable!(users -> clients (client_id));
diesel::joinable!(users -> roles (role_id));

diesel::allow_tables_to_appear_in_same_query!(
    clients,
    combined_mqtt_data,
    mqtt_data,
    otps,
    permissions,
    processed_data,
    raw_data,
    roles,
    service_requests,
    tests,
    user_capture_mappings,
    user_sessions,
    users,
);
