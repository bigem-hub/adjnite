# Security Policy

## Supported versions

`adjnite` is pre-release. Security fixes are applied to the active development branch until versioned releases begin.

| Version | Supported |
|---|---|
| pre-release (`main` / active panes) | yes |

## Reporting a vulnerability

Do **not** open a public issue for a suspected vulnerability.

Report privately to the project owner/maintainer through the private channel listed in `docs/PLACEHOLDERS.md` (security contact). Until a dedicated security contact is published, contact the repository owner directly and mark the report `adjnite security`.

Include:
- affected component/path
- impact and threat scenario
- reproduction steps or proof of concept
- suggested fix (if known)
- whether the issue may involve exposed secrets or personal data

We aim to acknowledge reports within 3 business days and provide a status update after triage.

## Security baseline (project rules)

- `GROQ_API_KEY` and all secrets are server-side only.
- Never commit real secrets; `.env.example` is placeholders only.
- Analytics are off by default.
- User data export and full account deletion must work end-to-end before release.
- Dependencies are scanned in CI (`cargo-audit`, `cargo-deny`, npm audit, secret scanning).
- See `docs/THREAT_MODEL.md` for STRIDE analysis and OWASP Top 10 mapping.
