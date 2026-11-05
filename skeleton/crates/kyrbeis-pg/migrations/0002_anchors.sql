-- Kyrbeis anchor schema (ANC-13).

CREATE TABLE anchors (
    digest_id          text PRIMARY KEY REFERENCES digests (id),
    ledger_id          text NOT NULL REFERENCES ledgers (id),
    root               bytea NOT NULL,
    state              text NOT NULL,
    receipts           bytea,
    attempts           int NOT NULL DEFAULT 0,
    bitcoin_height     bigint,
    bitcoin_block_hash bytea,
    proof              bytea,
    version            bigint NOT NULL DEFAULT 0,
    submitted_at       bigint,
    requested_at       bigint,
    last_error         text,
    failure_reason     text,
    updated_at         timestamptz NOT NULL DEFAULT now(),
    CHECK (state IN ('requested', 'pending', 'confirmed', 'failed')),
    CHECK (octet_length(root) = 32)
);

-- A confirmed anchor is never updated or deleted, and root never changes.
-- A superuser or table owner can still disable this trigger, which
-- verification is there to find.
CREATE FUNCTION anchor_guard() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.state = 'confirmed' THEN
        RAISE EXCEPTION 'confirmed anchors are not changed';
    END IF;
    IF TG_OP = 'UPDATE' AND NEW.root IS DISTINCT FROM OLD.root THEN
        RAISE EXCEPTION 'anchor root does not change';
    END IF;
    IF TG_OP = 'DELETE' THEN
        RETURN OLD;
    END IF;
    RETURN NEW;
END
$$;

CREATE TRIGGER anchor_guard BEFORE UPDATE OR DELETE ON anchors
    FOR EACH ROW EXECUTE FUNCTION anchor_guard();
