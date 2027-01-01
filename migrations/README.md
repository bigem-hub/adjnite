# migrations

- `0001_init.sql` — initial schema (Phase 0 contract). Safe for empty DB.
- Future migrations must follow expand/contract rules (`docs/adr/0004-data-encryption-and-retrieval.md`, `database-migrations` skill): separate schema/data migrations, no destructive edits to deployed migrations, use `CREATE INDEX CONCURRENTLY` outside transaction for existing tables.
