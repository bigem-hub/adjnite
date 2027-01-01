-- adjnite jobs queue (Task 3 / ADR-0008)
-- Durable Postgres-backed job queue claimed with FOR UPDATE SKIP LOCKED.

BEGIN;

-- Reuse job_status enum from 0001; ensure values needed by queue exist.
DO $$ BEGIN
  ALTER TYPE job_status ADD VALUE IF NOT EXISTS 'dead';
EXCEPTION WHEN duplicate_object THEN NULL; END $$;

CREATE TABLE IF NOT EXISTS jobs (
  id uuid PRIMARY KEY,
  job_type text NOT NULL,
  payload jsonb NOT NULL DEFAULT '{}'::jsonb,
  status job_status NOT NULL DEFAULT 'queued',
  attempts integer NOT NULL DEFAULT 0,
  max_attempts integer NOT NULL DEFAULT 5,
  run_at timestamptz NOT NULL DEFAULT now(),
  locked_until timestamptz,
  locked_by text,
  idempotency_key text,
  owner_user_id uuid,
  last_error text,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT jobs_attempts_nonnegative CHECK (attempts >= 0),
  CONSTRAINT jobs_max_attempts_positive CHECK (max_attempts > 0)
);

-- Idempotent enqueue: same key for same job type returns existing job.
CREATE UNIQUE INDEX IF NOT EXISTS jobs_type_idempotency_key_uidx
  ON jobs (job_type, idempotency_key)
  WHERE idempotency_key IS NOT NULL;

-- Claim query: queued jobs due now (or reclaimed after lock expiry).
CREATE INDEX IF NOT EXISTS jobs_claim_idx
  ON jobs (status, run_at, created_at)
  WHERE status = 'queued';

-- Reclaim expired running jobs.
CREATE INDEX IF NOT EXISTS jobs_locked_until_idx
  ON jobs (locked_until)
  WHERE status = 'running';

CREATE INDEX IF NOT EXISTS jobs_status_updated_idx
  ON jobs (status, updated_at DESC);

CREATE INDEX IF NOT EXISTS jobs_owner_idx
  ON jobs (owner_user_id, created_at DESC)
  WHERE owner_user_id IS NOT NULL;

DROP TRIGGER IF EXISTS jobs_set_updated_at ON jobs;
CREATE TRIGGER jobs_set_updated_at
  BEFORE UPDATE ON jobs
  FOR EACH ROW
  EXECUTE FUNCTION adjnite_set_updated_at();

COMMIT;
