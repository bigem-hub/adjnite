# adjnite design system (Phase 0)

> Contract for Pane 2 (web + design). Source of truth for visual/interaction decisions.
> Tokens live in `packages/tokens/tokens.json` and are generated to CSS + Android.

## 0. reference-derived feel (alice.tech)

Reference captured in `docs/reference/` (home/about/pricing/feature, 1440px + 390px).
We reproduce the *feel and structure* â€” not the assets.

### patterns to carry over
- **Demo-led sections**: every claim sits next to a real product surface.
- **One job per section**: eyebrow/label â†’ plain headline â†’ one-line support â†’ demo or proof.
- **Airy rhythm**: generous vertical spacing, calm pacing, no clutter.
- **Large rounded demo cards**: product UI framed in soft, rounded containers.
- **Pill actions**: one primary CTA, one quiet secondary.
- **Neutral base + one accent**: color is used for action and meaning, not decoration.
- **Cited answers**: evidence is visible (source chip / citation) in the UI.
- **Honest proof**: testimonials clearly labeled as placeholders; no unverifiable competitor claims.
- **Mobile parity**: same story, single column, CTA stays easy to reach.

### deliberate departures (adjnite, not Alice)
- Subject is a **personal goal engine** (year/quarter/week/today), not study.
- Warmer, paper-like base; paprika accent (not green/teal, not purple-blue).
- Original wordmark/icon/illustrations and goal-oriented demo content.
- Voice: short, plain, human, a little playful.

## 1. design principles
1. **Made from your life.** The product shows what it learned and why.
2. **One clear next move.** Every screen answers â€œwhat now?â€
3. **Calm confidence.** Spacious, readable, no hype.
4. **Proof over promise.** Demos, citations, progress â€” not slogans.
5. **Kind by default.** Easy to undo, easy to leave, clear about data/AI.

## 2. typography

Real pairing (not Inter/Roboto/Arial/system default):

| role | family | weight/style | use |
|---|---|---:|---|
| Display / H1-H2 | **Fraunces** (variable, soft-serif) | 500-700, optical size on | Hero/section headlines; warm, human, reflective |
| Body / UI | **DM Sans** (variable) | 400/500/600 | Body, UI labels, buttons, nav |
| Data / small mono | **IBM Plex Mono** | 400/500 | timestamps, tiny data labels only (sparingly) |

### type scale (desktop / mobile)
- Hero: 72/64 (clamp) / line 1.02 / tracking -0.03em
- H1: 56/44 / 1.06 / -0.02em
- H2: 40/32 / 1.12 / -0.015em
- H3: 28/24 / 1.2 / -0.01em
- Body L: 20/18 / 1.65
- Body: 17/16 / 1.7
- Small: 14/14 / 1.6
- Label: 13/13 / 1.4 / tracking 0.01em (sentence case; no all-caps labels)

Rules: line length <= 72ch for body (serif/display can go to ~78ch); generous line-height; no all-caps labels; no â€œaccent one word in a different colorâ€ headline trick.

## 3. color & surfaces

One strong accent: **paprika** (warm red-orange). Not green/teal. No purple-blue gradient.

### light (default)
- `bg`: #FBF8F3 (warm paper)
- `bg-subtle`: #F3EEE7 (section alternate)
- `surface`: #FFFFFF (cards)
- `surface-alt`: #F6F1EA
- `ink`: #1E1B19 (primary text)
- `ink-muted`: #5C5651 (secondary)
- `ink-faint`: #7A746E
- `border`: #E6E0D8
- `accent`: #D95C3B (paprika) â€” CTA, active, key highlights
- `accent-ink`: #FFFFFF
- `accent-soft`: #FBEAE5
- `success`: #3F7A5C (muted moss, functional only)
- `warn`: #C98A2A
- `danger`: #C84B4B
- `focus`: #1E1B19 (high-contrast ring) + accent offset

### dark
- `bg`: #171514
- `bg-subtle`: #1D1A18
- `surface`: #23201E
- `surface-alt`: #2A2624
- `ink`: #F3EEE8
- `ink-muted`: #C9C2BA
- `ink-faint`: #9A948D
- `border`: #3A3532
- `accent`: #E56D4E (lifted for contrast)
- `accent-ink`: #1A1412
- `accent-soft`: #3A2520
- `success`: #7CB08F
- `warn`: #E3B46A
- `danger`: #E07A73
- `focus`: #F3EEE8

Contrast targets: body text >= 4.5:1, large text/UI >= 3:1 (WCAG 2.2 AA). Both themes designed independently.

## 4. spacing, radii, layout

8px base rhythm.

- spacing scale: 4,8,12,16,24,32,48,64,96,128
- section padding (desktop): 96-128px vertical; (mobile): 64-80px
- content max width: 1200px (marketing), 1120px text-heavy; reading measure 72ch
- grid: 12-col desktop, 8-col tablet, 4-col mobile; 24px gutter (16px mobile)
- radii: xs 6, sm 10, md 16, lg 24, xl 32, pill 999px
- shadows: soft, low-contrast (no glow). `shadow-card`: 0 2px 8px rgba(30,27,25,.06), 0 12px 28px rgba(30,27,25,.04)
- borders: 1px `border` color; used for structure, not decoration.

## 5. components (core)
- **Nav**: wordmark left, links center/right, "Sign in" text, primary "Try for free" pill. Mobile: menu sheet, CTA remains visible.
- **Buttons**: primary (accent fill), secondary (outline), ghost (text). Min height 44px, radius pill.
- **Cards**: surface, radius lg/xl, border or soft shadow, generous padding.
- **Demo frame**: large rounded container holding product UI/mock; subtle inner border.
- **Pills/chips**: small rounded labels for sources/tags/status.
- **Citation chip**: clickable source reference (note title + anchor) â€” shows provenance.
- **Progress ring**: simple SVG ring, accent stroke, calm fill animation.
- **Input**: 48px height, radius md, clear label above, visible focus ring.
- **Accordion**: simple, keyboard operable, no layout jump.

## 6. motion

Purposeful, sparse (one orchestrated moment per view max).
- Hero: "Made from" source stack cycles in (fade/slide 200ms stagger) â†’ goal tiles settle in. Total < 900ms; respects reduced-motion (static final state).
- Section reveal: subtle opacity + 12px translateY, 400ms ease-out, once, on enter.
- Progress ring: stroke-dashoffset fill on reveal.
- Check-off: small scale/opacity confirmation, 180ms.
- Player: play/pause + progress only; no decorative motion.
- Easing: `cubic-bezier(.2,.8,.2,1)` (standard), `cubic-bezier(.2,0,0,1)` (decelerate).
- **prefers-reduced-motion**: disable non-essential motion; show final states.

## 7. accessibility (WCAG 2.2 AA)
- Color contrast AA (checked for both themes).
- Full keyboard support, visible focus ring (2px, high contrast, offset).
- Semantic HTML landmarks/headings; one H1 per page.
- Labels for all inputs; errors inline + specific.
- Tap targets >= 44x44px.
- Skip-to-content link.
- Images/icons: meaningful SVGs labeled; decorative hidden.
- Motion respects `prefers-reduced-motion`.
- Forms announce errors; no color-only meaning.

## 8. content & voice
- "adjnite" always lowercase everywhere (wordmark, nav, titles, emails, app name). Never capitalized. Rephrase to avoid sentence-initial position.
- Short, plain, human, a little playful. No hype ("supercharge", "unlock your potential").
- Say what it does. Show evidence. Admit limits.

## 9. unslop pass (Phase 0 interim; full pass Phase 4)

10 generic things avoided/fixed in this phase (and to enforce in later phases):
1. **No purple-blue gradient / glow** â€” warm paper base + single paprika accent.
2. **No default Inter-on-white** â€” Fraunces + DM Sans pairing with defined scale.
3. **No identical 3-card feature grid** â€” feature blocks use alternating demo-led layouts; grids vary by content.
4. **No hype copy** â€” plain, specific language ("made from your life", "one clear next move").
5. **No emoji icons** â€” original SVG icons/wordmark only.
6. **No accent-a-single-word headline gimmick** â€” headlines are one consistent treatment.
7. **No glassmorphism / blur-glow cards** â€” solid surfaces, soft shadow, real borders.
8. **No fake testimonials presented as real** â€” testimonials will be explicitly labeled placeholders.
9. **No generic "Trusted by logos" strip without proof** â€” omitted until real/approved.
10. **No all-caps micro-labels everywhere** â€” sentence-case labels; structure carries meaning.

Phase 4 will run the full unslop skill pass (https://github.com/heydamir/unslop, Damir Sokolovsky, CC BY 4.0) with Playwright + ffmpeg and record fixes.

## 10. responsive behavior
- Breakpoints: 360, 480, 768, 1024, 1280, 1440.
- Mobile-first CSS; layout reflows (no horizontal scroll).
- Demo cards stack below copy on mobile; nav collapses to menu; CTAs remain reachable.
- Type uses clamp() for hero/headings.
