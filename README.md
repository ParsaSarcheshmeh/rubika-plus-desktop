# Rubika Client (Unofficial Privacy-First Desktop App)

Unofficial desktop client for **Rubika** (`rubika.ir`) built in **Rust + Tauri v2** implementing the **MessengerGo v6** cryptographic protocol (`AES-256-CBC` + `RSA-1024 OAEP` + `RSA-SHA256` request signing) with zero telemetry.

## Privacy & Telemetry Blocking
- **Strict Host Allowlist:** Only `getdcmess.iranlms.ir`, `*.iranlms.ir`, `web.rubika.ir`, `rubika.ir`, and `botapi.rubika.ir` are permitted.
- **Blocked Trackers:** Unconditionally blocks `googletagmanager.com`, `google-analytics.com`, `firebase*.googleapis.com`, `sentry.io`, `crashlytics.com`, `appmetrica.yandex.com`, `fetch.adivery.com`, and `tapsell.ir`.
- **Ghost Mode:** Suppresses `seenChats`, `sendTyping`, and `setStatus` calls.

## Build & Run
```bash
npm install
npm run build
cd src-tauri && cargo test
cargo build --release
```
