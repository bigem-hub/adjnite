-- adjnite initial schema (Phase 0 contract)
-- Postgres + pgvector. UUIDv7 generated app-side (stored as uuid).
-- Reversible strategy: use down migrations in migrations/down/ (to be added in Phase 1 tooling).

BEGIN;

CREATE EXTENSION IF NOT EXISTS pgcrypto;
CREATE EXTENSION IF NOT EXISTS vector;
CREATE EXTENSION IF NOT EXISTS citext;

DO $$ BEGIN
  CREATE TYPE plan_tier AS ENUM ('free', 'pro');
EXCEPTION WHEN duplicate_object THEN NULL; END $$;
DO $$ BEGIN
  CREATE TYPE goal_horizon AS ENUM ('year', 'quarter', 'week');
EXCEPTION WHEN duplicate_object THEN NULL; END $$;
DO $$ BEGIN
  CREATE TYPE goal_status AS ENUM ('draft', 'active', 'paused', 'done', 'archived');
EXCEPTION WHEN duplicate_object THEN NULL; END $$;
DO $$ BEGIN
  CREATE TYPE task_status AS ENUM ('todo', 'in_progress', 'done', 'skipped', 'blocked');
EXCEPTION WHEN duplicate_object THEN NULL; END $$;
DO $$ BEGIN
  CREATE TYPE source_kind AS ENUM ('note', 'journal', 'habit_csv', 'habit_json', 'calendar_ics', 'answer', 'upload_text', 'upload_pdf', 'upload_docx', 'upload_image_ocr', 'other');
EXCEPTION WHEN duplicate_object THEN NULL; END $$;
DO $$ BEGIN
  CREATE TYPE source_status AS ENUM ('uploaded', 'scanning', 'processing', 'indexed', 'failed', 'deleted');
EXCEPTION WHEN duplicate_object THEN NULL; END $$;
DO $$ BEGIN
  CREATE TYPE ai_run_status AS ENUM ('queued', 'running', 'succeeded', 'failed', 'blocked_policy', 'unavailable');
EXCEPTION WHEN duplicate_object THEN NULL; END $$;
DO $$ BEGIN
  CREATE TYPE job_status AS ENUM ('queued', 'running', 'succeeded', 'failed', 'dead_letter', 'cancelled');
EXCEPTION WHEN duplicate_object THEN NULL; END $$;
DO $$ BEGIN
  CREATE TYPE sync_op AS ENUM ('upsert', 'delete');
EXCEPTION WHEN duplicate_object THEN NULL; END $$;

-- updated_at trigger
CREATE OR REPLACE FUNCTION adjnite_set_updated_at()
RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  NEW.updated_at = now();
  RETURN NEW;
END;
$$;

CREATE TABLE users (
  id uuid PRIMARY KEY,
  email citext UNIQUE,
  email_verified_at timestamptz,
  display_name text,
  password_hash text, -- Argon2id; null for passwordless-only accounts
  plan plan_tier NOT NULL DEFAULT 'free',
  is_admin boolean NOT NULL DEFAULT false,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  deleted_at timestamptz,
  version bigint NOT NULL DEFAULT 1
);
CREATE TRIGGER users_set_updated_at BEFORE UPDATE ON users FOR EACH ROW EXECUTE FUNCTION adjnite_set_updated_at();

CREATE TABLE devices (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  device_name text NOT NULL,
  platform text NOT NULL, -- web/android/ios/other
  push_token text,
  last_seen_at timestamptz,
  revoked_at timestamptz,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  deleted_at timestamptz,
  version bigint NOT NULL DEFAULT 1
);
CREATE INDEX devices_user_id_idx ON devices(user_id) WHERE deleted_at IS NULL;
CREATE TRIGGER devices_set_updated_at BEFORE UPDATE ON devices FOR EACH ROW EXECUTE FUNCTION adjnite_set_updated_at();

CREATE TABLE auth_sessions (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  device_id uuid REFERENCES devices(id) ON DELETE SET NULL,
  refresh_token_hash bytea NOT NULL UNIQUE,
  refresh_family uuid NOT NULL,
  expires_at timestamptz NOT NULL,
  revoked_at timestamptz,
  created_at timestamptz NOT NULL DEFAULT now(),
  last_used_at timestamptz,
  ip_hash text,
  user_agent text
);
CREATE INDEX auth_sessions_user_id_idx ON auth_sessions(user_id);
CREATE INDEX auth_sessions_family_idx ON auth_sessions(refresh_family);

CREATE TABLE passkey_credentials (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  credential_id bytea NOT NULL UNIQUE,
  public_key bytea NOT NULL,
  sign_count bigint NOT NULL DEFAULT 0,
  transports text[] NOT NULL DEFAULT '{}',
  name text,
  created_at timestamptz NOT NULL DEFAULT now(),
  last_used_at timestamptz,
  revoked_at timestamptz
);
CREATE INDEX passkey_credentials_user_id_idx ON passkey_credentials(user_id);

CREATE TABLE oauth_accounts (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  provider text NOT NULL,
  provider_subject text NOT NULL,
  email citext,
  created_at timestamptz NOT NULL DEFAULT now(),
  UNIQUE(provider, provider_subject)
);

CREATE TABLE profiles (
  user_id uuid PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
  timezone text NOT NULL DEFAULT 'UTC',
  locale text NOT NULL DEFAULT 'en-US',
  onboarding_completed_at timestamptz,
  ai_context_exclude_journal boolean NOT NULL DEFAULT false,
  coach_tone text NOT NULL DEFAULT 'direct_warm',
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  deleted_at timestamptz,
  version bigint NOT NULL DEFAULT 1
);
CREATE TRIGGER profiles_set_updated_at BEFORE UPDATE ON profiles FOR EACH ROW EXECUTE FUNCTION adjnite_set_updated_at();

CREATE TABLE life_areas (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  name text NOT NULL,
  description text,
  priority smallint,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  deleted_at timestamptz,
  version bigint NOT NULL DEFAULT 1,
  UNIQUE(user_id, name)
);
CREATE INDEX life_areas_user_id_idx ON life_areas(user_id) WHERE deleted_at IS NULL;
CREATE TRIGGER life_areas_set_updated_at BEFORE UPDATE ON life_areas FOR EACH ROW EXECUTE FUNCTION adjnite_set_updated_at();

CREATE TABLE goals (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  parent_id uuid REFERENCES goals(id) ON DELETE SET NULL,
  life_area_id uuid REFERENCES life_areas(id) ON DELETE SET NULL,
  horizon goal_horizon NOT NULL,
  title text NOT NULL,
  description text,
  why_this_fits_you text,
  success_metric text,
  target_value numeric,
  target_unit text,
  difficulty smallint CHECK (difficulty BETWEEN 1 AND 5),
  weekly_time_cost_minutes integer CHECK (weekly_time_cost_minutes >= 0),
  status goal_status NOT NULL DEFAULT 'draft',
  start_date date,
  due_date date,
  source_ai_run_id uuid,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  deleted_at timestamptz,
  version bigint NOT NULL DEFAULT 1
);
CREATE INDEX goals_user_horizon_idx ON goals(user_id, horizon) WHERE deleted_at IS NULL;
CREATE INDEX goals_parent_idx ON goals(parent_id) WHERE deleted_at IS NULL;
CREATE TRIGGER goals_set_updated_at BEFORE UPDATE ON goals FOR EACH ROW EXECUTE FUNCTION adjnite_set_updated_at();

CREATE TABLE milestones (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  goal_id uuid NOT NULL REFERENCES goals(id) ON DELETE CASCADE,
  title text NOT NULL,
  description text,
  due_date date,
  completed_at timestamptz,
  sort_order integer NOT NULL DEFAULT 0,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  deleted_at timestamptz,
  version bigint NOT NULL DEFAULT 1
);
CREATE INDEX milestones_goal_idx ON milestones(goal_id) WHERE deleted_at IS NULL;
CREATE TRIGGER milestones_set_updated_at BEFORE UPDATE ON milestones FOR EACH ROW EXECUTE FUNCTION adjnite_set_updated_at();

CREATE TABLE tasks (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  goal_id uuid REFERENCES goals(id) ON DELETE SET NULL,
  milestone_id uuid REFERENCES milestones(id) ON DELETE SET NULL,
  title text NOT NULL,
  description text,
  status task_status NOT NULL DEFAULT 'todo',
  due_at timestamptz,
  estimated_minutes integer CHECK (estimated_minutes >= 0),
  completed_at timestamptz,
  is_today_priority boolean NOT NULL DEFAULT false,
  priority_rank smallint CHECK (priority_rank BETWEEN 1 AND 3),
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  deleted_at timestamptz,
  version bigint NOT NULL DEFAULT 1
);
CREATE INDEX tasks_user_status_idx ON tasks(user_id, status) WHERE deleted_at IS NULL;
CREATE INDEX tasks_user_today_idx ON tasks(user_id, is_today_priority) WHERE deleted_at IS NULL;
CREATE TRIGGER tasks_set_updated_at BEFORE UPDATE ON tasks FOR EACH ROW EXECUTE FUNCTION adjnite_set_updated_at();

CREATE TABLE checkins (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  goal_id uuid REFERENCES goals(id) ON DELETE SET NULL,
  task_id uuid REFERENCES tasks(id) ON DELETE SET NULL,
  kind text NOT NULL, -- reflection/voice/progress
  prompt text,
  response_text text,
  mood smallint CHECK (mood BETWEEN 1 AND 5),
  energy smallint CHECK (energy BETWEEN 1 AND 5),
  source_audio_id uuid,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  deleted_at timestamptz,
  version bigint NOT NULL DEFAULT 1
);
CREATE INDEX checkins_user_created_idx ON checkins(user_id, created_at DESC) WHERE deleted_at IS NULL;
CREATE TRIGGER checkins_set_updated_at BEFORE UPDATE ON checkins FOR EACH ROW EXECUTE FUNCTION adjnite_set_updated_at();

CREATE TABLE reviews (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  period_kind text NOT NULL, -- week/month/quarter/year
  period_start date NOT NULL,
  period_end date NOT NULL,
  summary text,
  wins jsonb NOT NULL DEFAULT '[]'::jsonb,
  misses jsonb NOT NULL DEFAULT '[]'::jsonb,
  adjustments jsonb NOT NULL DEFAULT '[]'::jsonb,
  source_ai_run_id uuid,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  deleted_at timestamptz,
  version bigint NOT NULL DEFAULT 1,
  UNIQUE(user_id, period_kind, period_start, period_end)
);
CREATE TRIGGER reviews_set_updated_at BEFORE UPDATE ON reviews FOR EACH ROW EXECUTE FUNCTION adjnite_set_updated_at();

CREATE TABLE journal_entries (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  entry_date date NOT NULL,
  title_ciphertext bytea,
  body_ciphertext bytea NOT NULL,
  encryption_nonce bytea NOT NULL,
  encryption_key_id text NOT NULL,
  encryption_alg text NOT NULL DEFAULT 'xchacha20-poly1305',
  mood smallint CHECK (mood BETWEEN 1 AND 5),
  tags text[] NOT NULL DEFAULT '{}',
  exclude_from_ai boolean NOT NULL DEFAULT false,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  deleted_at timestamptz,
  version bigint NOT NULL DEFAULT 1
);
CREATE INDEX journal_entries_user_date_idx ON journal_entries(user_id, entry_date DESC) WHERE deleted_at IS NULL;
CREATE TRIGGER journal_entries_set_updated_at BEFORE UPDATE ON journal_entries FOR EACH ROW EXECUTE FUNCTION adjnite_set_updated_at();

CREATE TABLE sources (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  kind source_kind NOT NULL,
  status source_status NOT NULL DEFAULT 'uploaded',
  title text,
  original_filename text,
  content_type text,
  size_bytes bigint CHECK (size_bytes >= 0),
  storage_key text,
  sha256_hex text,
  extracted_text_storage_key text,
  error_message text,
  exclude_from_ai boolean NOT NULL DEFAULT false,
  metadata jsonb NOT NULL DEFAULT '{}'::jsonb,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  deleted_at timestamptz,
  version bigint NOT NULL DEFAULT 1
);
CREATE INDEX sources_user_kind_idx ON sources(user_id, kind) WHERE deleted_at IS NULL;
CREATE INDEX sources_user_status_idx ON sources(user_id, status) WHERE deleted_at IS NULL;
CREATE TRIGGER sources_set_updated_at BEFORE UPDATE ON sources FOR EACH ROW EXECUTE FUNCTION adjnite_set_updated_at();

CREATE TABLE chunks (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  source_id uuid NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
  chunk_index integer NOT NULL,
  text_content text NOT NULL,
  text_tsv tsvector GENERATED ALWAYS AS (to_tsvector('simple', coalesce(text_content, ''))) STORED,
  token_count integer,
  start_offset integer,
  end_offset integer,
  page_number integer,
  embedding vector(1536),
  embedding_model text,
  metadata jsonb NOT NULL DEFAULT '{}'::jsonb,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  deleted_at timestamptz,
  version bigint NOT NULL DEFAULT 1,
  UNIQUE(source_id, chunk_index)
);
CREATE INDEX chunks_source_idx ON chunks(source_id) WHERE deleted_at IS NULL;
CREATE INDEX chunks_user_idx ON chunks(user_id) WHERE deleted_at IS NULL;
CREATE INDEX chunks_text_tsv_idx ON chunks USING GIN (text_tsv);
CREATE INDEX chunks_embedding_idx ON chunks USING ivfflat (embedding vector_cosine_ops) WITH (lists = 100);
CREATE TRIGGER chunks_set_updated_at BEFORE UPDATE ON chunks FOR EACH ROW EXECUTE FUNCTION adjnite_set_updated_at();

CREATE TABLE ai_runs (
  id uuid PRIMARY KEY,
  user_id uuid REFERENCES users(id) ON DELETE SET NULL,
  feature text NOT NULL, -- ask, goal_plan, weekly_review, briefing, recap, checkin_feedback
  prompt_id text NOT NULL,
  prompt_version text NOT NULL,
  model text NOT NULL,
  provider text NOT NULL DEFAULT 'groq',
  status ai_run_status NOT NULL,
  input_hash text,
  input_tokens integer,
  output_tokens integer,
  total_tokens integer,
  latency_ms integer,
  cost_usd_micros bigint,
  schema_name text,
  schema_valid boolean,
  repair_attempted boolean NOT NULL DEFAULT false,
  citations_count integer,
  error_code text,
  error_message_safe text,
  metadata jsonb NOT NULL DEFAULT '{}'::jsonb,
  created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX ai_runs_user_created_idx ON ai_runs(user_id, created_at DESC);
CREATE INDEX ai_runs_feature_idx ON ai_runs(feature, created_at DESC);

CREATE TABLE sync_changes (
  change_id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  entity_type text NOT NULL,
  entity_id uuid NOT NULL,
  op sync_op NOT NULL,
  entity_version bigint NOT NULL,
  payload_hash text,
  changed_at timestamptz NOT NULL DEFAULT now(),
  device_id uuid REFERENCES devices(id) ON DELETE SET NULL
);
CREATE INDEX sync_changes_user_change_idx ON sync_changes(user_id, change_id);
CREATE INDEX sync_changes_entity_idx ON sync_changes(entity_type, entity_id);

CREATE TABLE notifications (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  kind text NOT NULL,
  title text NOT NULL,
  body text,
  status text NOT NULL DEFAULT 'pending',
  scheduled_for timestamptz,
  sent_at timestamptz,
  read_at timestamptz,
  metadata jsonb NOT NULL DEFAULT '{}'::jsonb,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  deleted_at timestamptz,
  version bigint NOT NULL DEFAULT 1
);
CREATE INDEX notifications_user_status_idx ON notifications(user_id, status) WHERE deleted_at IS NULL;
CREATE TRIGGER notifications_set_updated_at BEFORE UPDATE ON notifications FOR EACH ROW EXECUTE FUNCTION adjnite_set_updated_at();

CREATE TABLE usage_counters (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  period_start date NOT NULL,
  period_end date NOT NULL,
  metric text NOT NULL, -- ai_requests, ai_tokens, stt_seconds, tts_seconds, uploads_bytes
  value bigint NOT NULL DEFAULT 0,
  limit_value bigint,
  plan plan_tier NOT NULL DEFAULT 'free',
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  UNIQUE(user_id, period_start, metric)
);
CREATE TRIGGER usage_counters_set_updated_at BEFORE UPDATE ON usage_counters FOR EACH ROW EXECUTE FUNCTION adjnite_set_updated_at();

CREATE TABLE audit_log (
  id uuid PRIMARY KEY,
  user_id uuid REFERENCES users(id) ON DELETE SET NULL,
  actor_user_id uuid REFERENCES users(id) ON DELETE SET NULL,
  device_id uuid REFERENCES devices(id) ON DELETE SET NULL,
  action text NOT NULL,
  entity_type text,
  entity_id uuid,
  request_id text,
  ip_hash text,
  details jsonb NOT NULL DEFAULT '{}'::jsonb,
  created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX audit_log_user_created_idx ON audit_log(user_id, created_at DESC);
CREATE INDEX audit_log_action_idx ON audit_log(action, created_at DESC);

-- sync helper: bump version on update when client didn't.
CREATE OR REPLACE FUNCTION adjnite_bump_version()
RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  IF NEW.version IS NULL OR NEW.version <= OLD.version THEN
    NEW.version = OLD.version + 1;
  END IF;
  RETURN NEW;
END;
$$;

DO $$ DECLARE t text;
BEGIN
  FOREACH t IN ARRAY ARRAY['users','devices','profiles','life_areas','goals','milestones','tasks','checkins','reviews','journal_entries','sources','chunks','notifications']
  LOOP
    EXECUTE format('CREATE TRIGGER %I_bump_version BEFORE UPDATE ON %I FOR EACH ROW EXECUTE FUNCTION adjnite_bump_version()', t, t);
  END LOOP;
END $$;

COMMIT;
