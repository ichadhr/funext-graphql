CREATE TABLE public.users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username VARCHAR(255) NOT NULL UNIQUE,
    email VARCHAR(255) NOT NULL UNIQUE,
    password_hash VARCHAR(255) NOT NULL,
    role VARCHAR(50) NOT NULL DEFAULT 'user',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO "public"."users" ("id", "username", "email", "password_hash", "role", "created_at", "updated_at") VALUES
('ec05b422-8194-4568-9e4c-138da8d68fd6', 'admin', 'admin@admin.com', '$2a$12$EBxSF5MojZXl/dNqn.2TU.8F09TcBW2Bzj.CyE0maBIHK8EcHimbO', 'admin', '2025-08-20 16:54:28.953247+00', '2025-08-20 16:54:28.953247+00');
