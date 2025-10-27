-- Your SQL goes here

INSERT INTO roles (role_name, created_by)
VALUES 
(
    'super_admin',
    'default'
),
(
    'client_admin',
    'default'
);
INSERT INTO clients (org_id, client_name, api_endpoint, encryption_key, created_by)
VALUES (
    '1', 
    'etherwhere_owner', 
    'http://31.216.15.8', 
    'E!@TH**#$6ERE^*!H91233C3R##EAT3$$D1D991@@9THISF312', 
    'default'
),
(
    '2', 
    'test_client_1', 
    'http://31.216.15.8', 
    'E!@TH**#$6ERE^*!H91233C3R##EAT3$$D1D991@@9THISF312', 
    'default'
);
INSERT INTO users (client_id, email, user_name, password_hash, role_id)
VALUES
    (
        1,
        'farrokh@etherwhere.com',
        'etherwhere_user1',
        'h/SovYiWU0ajzVQuAPpRyZEQ34N+YANDYRTSPU0RpnWrBnroE2UrkzeH3fNVGnhjmwKm5YCYjgkw57/eV/I8aq0LtbVgzk1OtgSGDb3cNeNwUp2IH1JKIy/DF77WHvKK/5f8+OtTkZjt7OyfwjNJRsbCjsZ/qE075mlTX61F46UNx8Kr66GrSYk0lHoQTO8Hd+ds6rXsJ5Jw+Ul//UE8/vPS/6fq+7crc6eMlZClZ1uadX+jqxNHBDQy43sk2n4JemAn1U8yzlEu8VlRblTd4xCp0aWSEskjpxx7VD4kXsqKH4X9o8KpHFlF7I69PGFzwaDCYwxloDF1EnlYuCPHRw==',
        1
    ),
        (
        2,
        'gouthamk@vayavyalabs.com',
        'goutham',
        'h/SovYiWU0ajzVQuAPpRyZEQ34N+YANDYRTSPU0RpnWrBnroE2UrkzeH3fNVGnhjmwKm5YCYjgkw57/eV/I8aq0LtbVgzk1OtgSGDb3cNeNwUp2IH1JKIy/DF77WHvKK/5f8+OtTkZjt7OyfwjNJRsbCjsZ/qE075mlTX61F46UNx8Kr66GrSYk0lHoQTO8Hd+ds6rXsJ5Jw+Ul//UE8/vPS/6fq+7crc6eMlZClZ1uadX+jqxNHBDQy43sk2n4JemAn1U8yzlEu8VlRblTd4xCp0aWSEskjpxx7VD4kXsqKH4X9o8KpHFlF7I69PGFzwaDCYwxloDF1EnlYuCPHRw==',
        2
    ),
        (
        2,
        'test@etherwhere.com',
        'test',
        'Pzb6hnWbenJjuS88sL3Gu7ObyQY4EEW5ap21g2GERvaedJcJb7diLraYmyHyUGliiAwtEqrBnjLf4l+Yqg8HfQwsL2/VxetmmaxX5SuR8GN+1mR3UEQW70dcqEJuytnlUwwa7rPYDdSLtpY57raaYipms2CUR25Fq9/vKtl3kzPd8m8dONmn5f6Y943IA9C4RkTremYQHA5/Foa6HLWpgGbEBYqY9FIInQznqxP4oIwoNNp91KbRiqp/Z1WdvKtllYh6dRDCKLRoQ7c1QhNXKvK086I1UqaHXtRTxMOW8xnC2NnjgxG+fcW5QEgNPPIj5PeKveMzy2P2tpjT0MDywQ==',
        2
    ),
    (
        2,
        'danesh@vayavyalabs.com',
        'etherwhere_user2',
        'h/SovYiWU0ajzVQuAPpRyZEQ34N+YANDYRTSPU0RpnWrBnroE2UrkzeH3fNVGnhjmwKm5YCYjgkw57/eV/I8aq0LtbVgzk1OtgSGDb3cNeNwUp2IH1JKIy/DF77WHvKK/5f8+OtTkZjt7OyfwjNJRsbCjsZ/qE075mlTX61F46UNx8Kr66GrSYk0lHoQTO8Hd+ds6rXsJ5Jw+Ul//UE8/vPS/6fq+7crc6eMlZClZ1uadX+jqxNHBDQy43sk2n4JemAn1U8yzlEu8VlRblTd4xCp0aWSEskjpxx7VD4kXsqKH4X9o8KpHFlF7I69PGFzwaDCYwxloDF1EnlYuCPHRw==',
        2
    ),
        (
        1,
        'steve@etherwhere.com',
        'etherwhere_user3',
        'h/SovYiWU0ajzVQuAPpRyZEQ34N+YANDYRTSPU0RpnWrBnroE2UrkzeH3fNVGnhjmwKm5YCYjgkw57/eV/I8aq0LtbVgzk1OtgSGDb3cNeNwUp2IH1JKIy/DF77WHvKK/5f8+OtTkZjt7OyfwjNJRsbCjsZ/qE075mlTX61F46UNx8Kr66GrSYk0lHoQTO8Hd+ds6rXsJ5Jw+Ul//UE8/vPS/6fq+7crc6eMlZClZ1uadX+jqxNHBDQy43sk2n4JemAn1U8yzlEu8VlRblTd4xCp0aWSEskjpxx7VD4kXsqKH4X9o8KpHFlF7I69PGFzwaDCYwxloDF1EnlYuCPHRw==',
        1
    );
-- permissions for super_admin
INSERT INTO permissions (role_id, table_name, is_global, can_insert, can_update, can_delete, can_read)
VALUES
(
    1,
    'roles',
    TRUE,
    TRUE,
    TRUE,
    TRUE,
    TRUE
),
(
    1,
    'permissions',
    TRUE,
    TRUE,
    TRUE,
    TRUE,
    TRUE
),
(
    1,
    'clients',
    TRUE,
    TRUE,
    TRUE,
    TRUE,
    TRUE
),
(
    1,
    'users',
    TRUE,
    TRUE,
    TRUE,
    TRUE,
    TRUE
);
-- -- permissions for client_admin
-- (
--     2,
--     'users',
--     TRUE,
--     TRUE,
--     TRUE,
--     TRUE,
--     TRUE
-- ),
-- (
--     2,
--     'permissions',
--     TRUE,
--     TRUE,
--     TRUE,
--     TRUE,
--     TRUE
-- ),
-- (
--     2,
--     'roles',
--     TRUE,
--     TRUE,
--     TRUE,
--     TRUE,
--     TRUE
-- );