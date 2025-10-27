-- Your SQL goes here
CREATE TABLE tests (
    _id SERIAL PRIMARY KEY,
    capturedatetime TIMESTAMP NOT NULL,
    captureref SERIAL NOT NULL,
    capturedata BYTEA NOT NULL
);
