-- Your SQL goes here
 CREATE TABLE clients (
    client_id SERIAL PRIMARY KEY,
    org_id VARCHAR(50) UNIQUE NOT NULL, -- Unique organization identifier
    client_name VARCHAR(255) UNIQUE NOT NULL,
    api_endpoint VARCHAR(255) , -- API endpoint for the client
    encryption_key BYTEA, -- Client-specific encryption key
    created_by VARCHAR(255),
    updated_by VARCHAR(255),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);



