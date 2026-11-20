-- Kyrbeis sandbox schema (S4, S5.3). No triggers, no outbox, no anchors:
-- the tamper role may edit these rows, and verification is what finds it.
-- No password is set here; see docs/sandbox-setup.md.

CREATE SCHEMA IF NOT EXISTS sandbox;

CREATE TABLE IF NOT EXISTS sandbox.ledgers (
    id         text PRIMARY KEY,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS sandbox.tables (
    ledger_id text NOT NULL REFERENCES sandbox.ledgers (id),
    name      text NOT NULL,
    UNIQUE (ledger_id, name)
);

CREATE TABLE IF NOT EXISTS sandbox.blocks (
    ledger_id    text NOT NULL REFERENCES sandbox.ledgers (id),
    height       bigint NOT NULL,
    first_seq    bigint NOT NULL,
    last_seq     bigint NOT NULL,
    committed_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (ledger_id, height)
);

CREATE TABLE IF NOT EXISTS sandbox.revisions (
    ledger_id       text NOT NULL,
    seq             bigint NOT NULL,
    block_height    bigint NOT NULL,
    table_name      text NOT NULL,
    document_id     text NOT NULL,
    version         bigint NOT NULL,
    deleted         boolean NOT NULL,
    canonical_bytes bytea NOT NULL,
    leaf_hash       bytea NOT NULL,
    UNIQUE (ledger_id, seq),
    UNIQUE (ledger_id, table_name, document_id, version),
    FOREIGN KEY (ledger_id, block_height) REFERENCES sandbox.blocks (ledger_id, height),
    CHECK (octet_length(leaf_hash) = 32)
);

CREATE TABLE IF NOT EXISTS sandbox.digests (
    id        text PRIMARY KEY,
    ledger_id text NOT NULL REFERENCES sandbox.ledgers (id),
    tip_seq   bigint NOT NULL,
    tree_size bigint NOT NULL,
    root      bytea NOT NULL,
    issued_at text NOT NULL,
    UNIQUE (ledger_id, tree_size),
    CHECK (octet_length(root) = 32)
);

CREATE TABLE IF NOT EXISTS sandbox.sandboxes (
    ledger_id       text PRIMARY KEY,
    created_at_secs bigint NOT NULL
);

CREATE INDEX IF NOT EXISTS sandboxes_created_at_secs
    ON sandbox.sandboxes (created_at_secs);

-- Roles are cluster-wide, so create the role only when it is missing.
DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'sandbox_tamper') THEN
        CREATE ROLE sandbox_tamper LOGIN;
    END IF;
END
$$;

-- Strip extra rights only when present: managed hosts (Neon) refuse even
-- NOSUPERUSER from a non-superuser owner, and a new role has none of them.
DO $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM pg_roles
        WHERE rolname = 'sandbox_tamper'
          AND (rolsuper OR rolcreatedb OR rolcreaterole OR rolreplication OR rolbypassrls)
    ) THEN
        ALTER ROLE sandbox_tamper NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS;
    END IF;
END
$$;

-- The tamper role sees nothing outside the sandbox schema.
REVOKE ALL ON SCHEMA public FROM PUBLIC;
GRANT ALL ON SCHEMA public TO CURRENT_USER;
REVOKE ALL ON SCHEMA public FROM sandbox_tamper;
REVOKE ALL ON ALL TABLES IN SCHEMA public FROM PUBLIC;
REVOKE ALL ON ALL TABLES IN SCHEMA public FROM sandbox_tamper;
REVOKE ALL ON ALL SEQUENCES IN SCHEMA public FROM PUBLIC;
REVOKE ALL ON ALL SEQUENCES IN SCHEMA public FROM sandbox_tamper;

REVOKE ALL ON SCHEMA sandbox FROM PUBLIC;
REVOKE ALL ON SCHEMA sandbox FROM sandbox_tamper;
REVOKE ALL ON ALL TABLES IN SCHEMA sandbox FROM PUBLIC;
REVOKE ALL ON ALL TABLES IN SCHEMA sandbox FROM sandbox_tamper;
GRANT USAGE ON SCHEMA sandbox TO sandbox_tamper;
GRANT SELECT ON sandbox.revisions TO sandbox_tamper;
GRANT UPDATE (canonical_bytes) ON sandbox.revisions TO sandbox_tamper;
