CREATE TABLE monitored_services (
    id BIGSERIAL PRIMARY KEY,

    name VARCHAR(150) NOT NULL,

    url TEXT NOT NULL,

    status VARCHAR(20) NOT NULL DEFAULT 'UNKNOWN',

    last_response_ms BIGINT,

    last_checked_at TIMESTAMPTZ,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE monitoring_checks (
    id BIGSERIAL PRIMARY KEY,

    service_id BIGINT NOT NULL
        REFERENCES monitored_services(id)
        ON DELETE CASCADE,

    is_success BOOLEAN NOT NULL,

    status_code INTEGER,

    response_time_ms BIGINT,

    checked_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_checks_service_time
ON monitoring_checks(service_id, checked_at DESC);
