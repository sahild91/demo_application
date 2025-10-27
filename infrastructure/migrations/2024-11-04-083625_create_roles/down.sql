-- This file should undo anything in `up.sql`
DROP TABLE roles;
DROP TABLE permissions;
DROP FUNCTION IF EXISTS check_table_name() CASCADE;
DROP TRIGGER IF EXISTS validate_table_name ON permissions;