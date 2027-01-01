# adjnite placeholders / owner decisions

Everything here is a placeholder or an assumption that must be confirmed, registered, or replaced.
`adjnite` is always lowercase in code/names. Do **not** assume a domain, app store listing, company entity, or social handle exists.

## Brand / public identity

| Item | Current placeholder | Owner action required | Status |
|---|---|---|---|
| Product name | `adjnite` (locked, lowercase) | Confirm trademark/search; keep lowercase in product | assumed |
| Domain | none (do not assume `adjnite.com`) | Register/choose domain; update env/README/deploy | pending |
| Public website URL | `http://localhost:3000` (local only) | Set staging/prod URLs after domain/host chosen | pending |
| Social handles | none | Check/register handles if desired (e.g. X/Instagram/YouTube) | pending |
| Contact email | none | Create support/privacy/security email addresses | pending |
| Security contact | repository owner private contact (unspecified) | Publish a real security reporting contact in `SECURITY.md` | pending |
| Privacy contact | none | Publish privacy/data-request contact | pending |
| Company/legal entity | none | Decide owner/entity for terms/privacy/app store | pending |
| Company address | none | Add legal address if required for policies/store | pending |
| Terms of Service URL | none | Draft/publish before public launch | pending |
| Privacy Policy URL | none | Draft/publish before public launch | pending |

## App/store identifiers

| Item | Current placeholder | Owner action required | Status |
|---|---|---|---|
| Android applicationId | `com.adjnite.app` | Confirm ownership/availability in Google Play; change only with migration plan | assumed |
| Android signing keystore | not created | Generate keystore, store in secret manager/GitHub secrets | pending |
| Google Play listing | none | Create Play Console listing only when ready | pending |
| Apple/iOS presence | none | Explicitly out of scope for now (web + Android only) | decided |

## Infrastructure / services

| Item | Current placeholder | Owner action required | Status |
|---|---|---|---|
| Deployment host | TBD (see ADR 0001) | Choose small cost-sensible host (Fly.io/Render/Hetzner/etc.), record ADR | pending |
| Production database | local postgres container | Provision managed Postgres with pgvector/backups | pending |
| Production object storage | local minio | Provision S3-compatible bucket `adjnite` | pending |
| Production Redis | local redis container | Provision managed Redis | pending |
| Secret manager | none | Choose secret manager (GitHub Actions secrets + cloud secret store) | pending |
| Error tracking | none | Choose Sentry/self-hosted option; keep PII out of logs | pending |
| OTEL backend | local/placeholder endpoint | Choose metrics/logs/traces backend | pending |
| Domain/TLS | none | Configure DNS/TLS after domain chosen | pending |

## AI / product

| Item | Current placeholder | Owner action required | Status |
|---|---|---|---|
| Groq API key | `replace-with-groq-api-key` | Set real `GROQ_API_KEY` in secret manager/env (server only) | pending |
| Groq model | `replace-with-approved-groq-model` | Select approved Groq model; record in ADR/config | pending |
| AI daily token budget | `100000` (placeholder) | Set real budget/alerts based on cost tolerance | pending |
| AI fallback behavior | `local_plan_only` placeholder | Define exact fallback UX/copy when Groq unavailable | pending |
| Distress support resources | "suggest reaching out to someone trusted or a local helpline" | Add country-appropriate helpline/resource copy per locale before launch | pending |

## Content / marketing claims (must be real or removed)

| Item | Current placeholder | Owner action required | Status |
|---|---|---|---|
| Testimonials | none (do not invent) | Only add real testimonials with consent | pending |
| User counts / stats | none (do not invent) | Only publish measured stats | pending |
| "Trusted by" logos | none | Only use with written permission | pending |
| Pricing/plan claims | none | Decide pricing before publishing | pending |
| Launch date claims | none | Do not publish speculative dates | pending |

## Legal/compliance

| Item | Current placeholder | Owner action required | Status |
|---|---|---|---|
| Data retention policy | TBD | Define retention for notes/journal/imports/chat logs | pending |
| Data export format | TBD | Define export schema/format (JSON/CSV/ZIP) | pending |
| Account deletion SLA | TBD | Define deletion behavior/SLA; verify end-to-end | pending |
| Age/minor policy | TBD | Decide age gate/policy before launch | pending |
| Analytics policy | off by default | Keep off by default; document opt-in if ever added | decided |

## Release/CI secrets (GitHub secrets / secret manager)

| Secret name | Purpose | Status |
|---|---|---|
| `GROQ_API_KEY` | server-side AI gateway calls / eval runs | pending |
| `ADJNITE_ANDROID_KEYSTORE_BASE64` | signed Android release | pending |
| `ADJNITE_ANDROID_KEYSTORE_PASSWORD` | signed Android release | pending |
| `ADJNITE_ANDROID_KEY_ALIAS` | signed Android release | pending |
| `ADJNITE_ANDROID_KEY_PASSWORD` | signed Android release | pending |
| `ADJNITE_DEPLOY_TOKEN` / cloud credentials | deploy workflow | pending |

## Rule

If a feature needs a placeholder value, add it here and in the relevant code/docs with `adjnite`/`ADJNITE_` naming. Never hardcode a real secret.
