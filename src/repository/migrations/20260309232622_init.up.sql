CREATE TABLE app_user (
    id BIGSERIAL PRIMARY KEY ,
    username VARCHAR(255),
    password VARCHAR(255),
    created_at TIMESTAMP DEFAULT now(),
    updated_at TIMESTAMP DEFAULT now()
);

CREATE TABLE todo (
    id BIGSERIAL PRIMARY KEY ,
    user_id BIGINT REFERENCES app_user(id),
    title VARCHAR(255),
    text TEXT,
    created_at TIMESTAMP DEFAULT now(),
    updated_at TIMESTAMP DEFAULT now()
);
