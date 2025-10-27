-- up.sql
CREATE TABLE service_requests (
    _id SERIAL PRIMARY KEY,
    client_id INTEGER NOT NULL REFERENCES clients(client_id) ON DELETE CASCADE,
    user_id INTEGER NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    request_type VARCHAR(50) NOT NULL, -- e.g., 'password_reset', 'bug_report'
    description TEXT,
    status VARCHAR(20) NOT NULL DEFAULT 'open', -- e.g., 'open', 'in_progress', 'closed'
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);