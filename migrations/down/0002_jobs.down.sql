-- reverse of 0002_jobs.sql
BEGIN;
DROP TABLE IF EXISTS jobs;
-- job_status enum values are left in place (Postgres cannot remove enum values safely).
COMMIT;
