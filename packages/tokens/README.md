# @adjnite/tokens

Single source of truth for adjnite design tokens.

- Source: `tokens.json`
- Generated CSS: `build/tokens.css` (import in web)
- Generated Android: `build/android/AdjniteTokens.kt` (copy/import in Android module)

## build

```sh
node build/build.mjs
```

## contract
- Accent is paprika (not green/teal).
- Light + dark themes are both defined.
- Any token change is a contract change: add an ADR and note in `docs/team/CHANGES.md`.
