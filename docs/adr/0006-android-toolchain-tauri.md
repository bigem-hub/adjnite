# ADR 0006: Android App Toolchain (Tauri v2 Mobile)

- Status: accepted (Phase 0)
- Date: 2027-01-01
- Owners: pane 3 (rust core + android)

## Context

The brief requires "Rust-built Android APK" and suggests "best verified current option: Tauri Mobile or Dioxus Mobile; check current tooling and justify in an ADR". The app must:
- use adjnite-core (Rust) for domain/sync/planning logic
- consume Pane 2 design tokens from `/packages/tokens`
- talk only to Pane 1 `/v1` API
- support offline SQLite, background sync, notifications, background audio, Keystore tokens, biometric lock
- be buildable as debug APK / release AAB/APK with clear commands

Environment observed (this session): Android SDK present (`C:\Users\bigem\AppData\Local\Android\Sdk`), NDK `29.0.13846066` present, platform-tools/adb present, JDK 17 present, Rust stable installed. No emulator/device verified.

## Decision

Use **Tauri v2** (stable 2.x; `tauri@2.0.0` released, 2.x line active) for the Android shell.

Architecture:
- `apps/android/src-tauri/` — Tauri Rust backend: commands expose adjnite-core, SQLite, sync, secure storage bindings.
- `apps/android/src/` — web UI shell (HTML/CSS/JS/TS minimal) consuming `/packages/tokens/build/tokens.css` and Pane 2 component patterns; packaged by Tauri into Android WebView.
- `adjnite-core` is a normal Rust crate dependency used by src-tauri; core remains pure/no-I/O.

Why Tauri v2 over Dioxus mobile:
- Tauri v2 mobile is stable and documented for Android/iOS project generation (`tauri android init/build`).
- Dioxus mobile is usable but the observed crates show alpha-era churn in the 0.6+ line (`dioxus 0.8.0-alpha.4` appears in search) and mobile tooling/docs are less standardized for production APK signing/release checklists.
- Tauri gives a clear Gradle Android project (`gen/android`) which fits WorkManager/Keystore/notification/media integration.
- Webview UI lets us directly reuse Pane 2 tokens/CSS and keep visual parity.

Tradeoffs / risks:
- WebView UI is not native Compose; performance is fine for this product but must be tested on low-end devices.
- Background audio/WorkManager/Keystore/biometrics require Kotlin/Java plugins or Tauri plugins; these must be implemented carefully and verified on device.
- Tauri mobile build requires Node/npm, Android SDK/NDK/JDK, and `cargo-ndk`/Gradle toolchain alignment.

## Consequences

- Positive: fast path to APK with Rust core and shared tokens.
- Positive: Android project is inspectable and can accept native plugins.
- Negative: Some native capabilities need plugin work (notifications, background sync, media session, biometric, keystore). Phase 2/3 will implement minimal plugins.
- Mitigation: keep native plugin surface small; document unverified device behavior.

## Verification

- `cargo check -p adjnite-core` passes.
- `cargo tauri android init` generates project (when toolchain installed).
- `cargo tauri android dev` / `cargo tauri android build` produces APK.
- Manual device checklist for offline, notifications, background audio, biometric.
