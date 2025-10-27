CREATE TABLE users (
    user_id SERIAL PRIMARY KEY,
    client_id INT REFERENCES clients(client_id) ON DELETE CASCADE NOT NULL,
    mqtt_enabled BOOLEAN DEFAULT TRUE NOT NULL,
    -- bearer_id VARCHAR(512) UNIQUE NOT NULL, 
    email VARCHAR(255),
    user_name VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(512) NOT NULL,
    role_id INT REFERENCES roles(role_id) ON DELETE CASCADE NOT NULL,
    -- is_verified BOOLEAN DEFAULT FALSE NOT NULL,
    first_login BOOLEAN DEFAULT TRUE NOT NULL,
    created_by INT REFERENCES users(user_id),
    updated_by INT REFERENCES users(user_id),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
CREATE TABLE user_sessions (
    session_id SERIAL PRIMARY KEY,
    user_id INT NOT NULL,
    session_token VARCHAR(255) UNIQUE NOT NULL,
    exp_time TIMESTAMP NOT NULL,
    login_time TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    logout_time TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(user_id)
);

CREATE TABLE otps (
    _id SERIAL PRIMARY KEY,
    user_email VARCHAR(255),
    verification_code INTEGER NOT NULL,
    created_on TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    is_password_reset BOOLEAN NOT NULL,
    attempts INTEGER DEFAULT 1,
    last_attempt_on TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Create a function to increment the attempts field with a max of 10 per day and reset after 1 day
CREATE OR REPLACE FUNCTION increment_attempts()
RETURNS TRIGGER AS $$
BEGIN
    IF NEW.last_attempt_on::date < CURRENT_DATE THEN
        NEW.attempts = 1;
        NEW.last_attempt_on = CURRENT_TIMESTAMP;
    ELSE
        IF NEW.attempts < 10 THEN
            NEW.attempts = NEW.attempts + 1;
            NEW.last_attempt_on = CURRENT_TIMESTAMP;
        ELSE
            RAISE EXCEPTION 'Maximum update attempts reached for today';
        END IF;
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Create a trigger to call the function on update
CREATE TRIGGER update_attempts_trigger
BEFORE UPDATE ON otps
FOR EACH ROW
EXECUTE FUNCTION increment_attempts();