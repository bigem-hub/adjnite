# ADR-0001 — design direction and token contract

- status: accepted (Phase 0)
- date: 2027-01-01
- owner: pane 2 (web + design)

## context
adjnite is a personal goal engine. The brief requires the web/app feel to be modeled on https://alice.tech's structure and rhythm, with original brand/copy/assets and our own product.

## decision
- Carry over alice.tech's demo-led, airy, one-job-per-section structure and calm product surfaces.
- Use original warm "paper + paprika" visual system (accent #D95C3B light / #E56D4E dark). No green/teal accent. No purple-blue gradients.
- Typography: Fraunces (display) + DM Sans (body/UI) + IBM Plex Mono (sparingly).
- "adjnite" always lowercase; signature nudge-dot mark in the wordmark/icon.
- Tokens are the contract: `packages/tokens/tokens.json` generates CSS and Android outputs.

## consequences
- Web and Android must consume the same token source.
- Any token or brand-contract change needs an ADR entry and `docs/team/CHANGES.md` note.
- Testimonials/comparisons must remain honest (placeholders labeled; no unverifiable claims).
