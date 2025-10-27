-- Your SQL goes here
CREATE TABLE user_capture_mappings (
    _id SERIAL PRIMARY KEY,
    user_id INT NOT NULL,
    session_id INT NOT NULL,
    captureid VARCHAR(100) UNIQUE NOT NULL, -- Capture reference as a unique identifier
    captureref VARCHAR(255) NOT NULL, -- Reference to the capture
    capture_time TIMESTAMP, -- Timestamp of the capture
    created_by VARCHAR(255),
    updated_by VARCHAR(255),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (user_id, captureid),
    FOREIGN KEY (user_id) REFERENCES users(user_id),
    FOREIGN KEY (session_id) REFERENCES user_sessions(session_id)
);
