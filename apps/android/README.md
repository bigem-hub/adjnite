## Android (Pane 3)

A minimal, honest Android shell for adjnite is implemented at pps/android (Kotlin + Jetpack Compose, Gradle).

### What exists
- Branded Compose UI: Today / Plan / Check-in / Settings tabs (placeholder content, no fake backend data).
- Debug and release build types (com.adjnite.app, debug suffix for debug builds).
- Config hook: ADJNITE_API_BASE_URL in gradle.properties (defaults to emulator localhost http://10.0.2.2:8787).

### Requirements
- JDK 17
- Android SDK (platforms/build-tools installed; this machine has SDK at C:\Users\bigem\AppData\Local\Android\Sdk)

### Build
`powershell
cd \wsl.localhost\Ubuntu\home\bigem\adjnite\apps\android
$env:JAVA_HOME='C:\Program Files\Eclipse Adoptium\jdk-17.0.21.10002-hotspot'
.\gradlew.bat :app:assembleDebug
`

Release APK (unsigned unless signing is configured):
`powershell
.\gradlew.bat :app:assembleRelease
`

### APK output
- Debug: pps/android/app/build/outputs/apk/debug/app-debug.apk
- Release: pps/android/app/build/outputs/apk/release/app-release-unsigned.apk (or signed name when signing configured)

### Notes / limits
- No real auth/sync/AI calls yet (Pane 1 API contract exists but backend runtime is not wired in this environment).
- No secrets in the APK. Groq keys remain server-side only.
- If Gradle distribution download is blocked, point gradle/wrapper/gradle-wrapper.properties to a locally available Gradle distribution.

## Built APKs (local)

- Debug (installable): `app/build/outputs/apk/debug/app-debug.apk`
- Release (unsigned): `app/build/outputs/apk/release/app-release-unsigned.apk`
- Release (signed, local dev keystore): `app/build/outputs/apk/release/app-release-signed.apk`

Build used (Windows): JDK 17 + Android SDK at `C:\Users\bigem\AppData\Local\Android\Sdk`.
Signing (local dev): generated a temporary local keystore and signed with Android build-tools `apksigner` (for local install/testing only; use a real release keystore for Play).
