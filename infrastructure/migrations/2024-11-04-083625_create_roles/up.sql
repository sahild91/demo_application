-- Your SQL goes here

CREATE TABLE roles (
    role_id SERIAL PRIMARY KEY,
    role_name VARCHAR(50) UNIQUE NOT NULL,
    created_by VARCHAR(255),
    updated_by VARCHAR(255),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE permissions (
    _id SERIAL PRIMARY KEY,
    role_id INTEGER NOT NULL REFERENCES roles(role_id) ON DELETE CASCADE,
    table_name TEXT NOT NULL ,
    can_insert BOOLEAN DEFAULT FALSE NOT NULL,
    can_update BOOLEAN DEFAULT FALSE NOT NULL,
    can_delete BOOLEAN DEFAULT FALSE NOT NULL,
    can_read BOOLEAN DEFAULT FALSE NOT NULL,
    is_global BOOLEAN DEFAULT FALSE NOT NULL,
    -- is_field_level_permissions BOOLEAN DEFAULT FALSE,
    -- field_level_permissions JSONB,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
    -- CHECK (is_field_level_permissions = FALSE OR field_level_permissions IS NOT NULL)
);


CREATE OR REPLACE FUNCTION is_valid_table_name(table_name TEXT)
RETURNS BOOLEAN AS $$
BEGIN
    RETURN EXISTS (
        SELECT 1
        FROM information_schema.tables
        WHERE table_schema = 'public' -- Adjust the schema if needed
          AND table_name = table_name
    );
END;
$$ LANGUAGE plpgsql;
CREATE OR REPLACE FUNCTION check_table_name()
RETURNS TRIGGER AS $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM information_schema.tables
        WHERE table_schema = 'public' -- Adjust the schema if needed
          AND table_name = NEW.table_name
    ) THEN
        RAISE EXCEPTION 'Table "%" does not exist', NEW.table_name;
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER validate_table_name
BEFORE INSERT OR UPDATE ON permissions
FOR EACH ROW
EXECUTE FUNCTION check_table_name();

