# @adjnite/web

Next.js (App Router, TypeScript) + Tailwind web app for adjnite.

## status
Phase 0 scaffold. Marketing site and app screens are in progress (Pane 2).

## dev
```sh
npm install
npm run dev
```

## checks
```sh
npm run lint
npm run typecheck
npm run build
```

## contracts
- Tokens: `../../packages/tokens/build/tokens.css` (source `../../packages/tokens/tokens.json`)
- API: will consume Pane 1 `openapi.yaml` (typed clients + mocks) when published.
- Core: will consume Pane 3 `adjnite-core` contract when published.
