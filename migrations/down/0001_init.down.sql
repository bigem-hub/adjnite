-- Down migration for 0001_init.sql (Phase 0/1 tooling)
-- WARNING: destructive; drops all adjnite tables/types. Use only in local/dev reset.
BEGIN;
DROP TABLE IF EXISTS audit_log, notifications, usage_counters, sync_changes, embeddings, chunks, sources, attachments,
  voice_sessions, ai_runs, briefing_segments, briefings, checkins, habits, habit_logs, tasks, goals, life_areas, profiles,
  passkey_credentials, oauth_accounts, auth_sessions, devices, users CASCADE;
DROP FUNCTION IF EXISTS adjnite_set_updated_at();
DROP TYPE IF EXISTS sync_op, job_status, ai_run_status, source_status, source_kind, task_status, goal_status, goal_horizon, plan_tier;
COMMIT;
