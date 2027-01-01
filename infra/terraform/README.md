# adjnite terraform (Phase 3)

Infrastructure as code for `adjnite` (small, cost-sensible deployment).

Planned layout:

```text
infra/terraform/
  modules/
    adjnite-app/
    adjnite-data/
  envs/
    staging/
    production/
```

Rules:
- remote state with locking/encryption
- no secrets in `.tf`/`.tfvars` (use secret manager / TF_VAR_*)
- `plan` reviewed before `apply`
- separate staging/production state

See `docs/adr/0001-deployment-host.md`.
