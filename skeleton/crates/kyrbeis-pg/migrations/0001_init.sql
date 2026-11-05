-- Kyrbeis journal schema (PGJ-4 to PGJ-7).

CREATE TABLE ledgers (
    id         text PRIMARY KEY,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE tables (
    ledger_id text NOT NULL REFERENCES ledgers (id),
    name      text NOT NULL,
    UNIQUE (ledger_id, name)
);

CREATE TABLE blocks (
    ledger_id    text NOT NULL REFERENCES ledgers (id),
    height       bigint NOT NULL,
    first_seq    bigint NOT NULL,
    last_seq     bigint NOT NULL,
    committed_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (ledger_id, height)
);

CREATE TABLE revisions (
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
    FOREIGN KEY (ledger_id, block_height) REFERENCES blocks (ledger_id, height),
    CHECK (octet_length(leaf_hash) = 32)
);

CREATE TABLE digests (
    id        text PRIMARY KEY,
    ledger_id text NOT NULL REFERENCES ledgers (id),
    tip_seq   bigint NOT NULL,
    tree_size bigint NOT NULL,
    root      bytea NOT NULL,
    issued_at text NOT NULL,
    UNIQUE (ledger_id, tree_size),
    CHECK (octet_length(root) = 32)
);

CREATE TABLE outbox (
    id         bigserial PRIMARY KEY,
    ledger_id  text NOT NULL REFERENCES ledgers (id),
    kind       text NOT NULL,
    payload    jsonb NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    acked_at   timestamptz
);

CREATE INDEX outbox_pending ON outbox (kind, id) WHERE acked_at IS NULL;

-- Append-only guards. They make ordinary SQL edits fail; a superuser or table
-- owner can still disable them, which verification is there to find.
CREATE FUNCTION reject_change() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'append-only table';
END
$$;

CREATE TRIGGER revisions_append_only BEFORE UPDATE OR DELETE ON revisions
    FOR EACH ROW EXECUTE FUNCTION reject_change();
CREATE TRIGGER blocks_append_only BEFORE UPDATE OR DELETE ON blocks
    FOR EACH ROW EXECUTE FUNCTION reject_change();
CREATE TRIGGER digests_append_only BEFORE UPDATE OR DELETE ON digests
    FOR EACH ROW EXECUTE FUNCTION reject_change();
CREATE TRIGGER tables_append_only BEFORE UPDATE OR DELETE ON tables
    FOR EACH ROW EXECUTE FUNCTION reject_change();

CREATE FUNCTION reject_truncate() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'append-only table';
END
$$;

CREATE TRIGGER revisions_no_truncate BEFORE TRUNCATE ON revisions
    FOR EACH STATEMENT EXECUTE FUNCTION reject_truncate();
CREATE TRIGGER blocks_no_truncate BEFORE TRUNCATE ON blocks
    FOR EACH STATEMENT EXECUTE FUNCTION reject_truncate();
CREATE TRIGGER digests_no_truncate BEFORE TRUNCATE ON digests
    FOR EACH STATEMENT EXECUTE FUNCTION reject_truncate();
CREATE TRIGGER tables_no_truncate BEFORE TRUNCATE ON tables
    FOR EACH STATEMENT EXECUTE FUNCTION reject_truncate();
CREATE TRIGGER outbox_no_truncate BEFORE TRUNCATE ON outbox
    FOR EACH STATEMENT EXECUTE FUNCTION reject_truncate();

CREATE FUNCTION outbox_guard() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        RAISE EXCEPTION 'outbox rows are not deleted';
    END IF;
    IF OLD.acked_at IS NOT NULL OR NEW.acked_at IS NULL
       OR (to_jsonb(NEW) - 'acked_at') IS DISTINCT FROM (to_jsonb(OLD) - 'acked_at') THEN
        RAISE EXCEPTION 'outbox rows only gain acked_at once';
    END IF;
    RETURN NEW;
END
$$;

CREATE TRIGGER outbox_guard BEFORE UPDATE OR DELETE ON outbox
    FOR EACH ROW EXECUTE FUNCTION outbox_guard();
