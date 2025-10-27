-- This file should undo anything in `up.sql`
DELETE FROM permissions WHERE role_id = 1;
DELETE FROM users WHERE email IN ('gouthamk@vayavyalabs.com', 'farrokh@etherwhere.com');
DELETE FROM clients WHERE org_id = '1';
DELETE FROM roles WHERE role_name IN ('super_admin', 'client_admin');