# Rubika Plus (`rubika-plus`)

> A fast, privacy-first, zero-telemetry desktop & mobile client for Rubika messenger built with Rust, Tauri v2, and React.

## Screenshots

### Rubika Plus — Desktop (Obsidian Liquid Glass Prism)
![Rubika Plus — Desktop (Obsidian Liquid Glass Prism)](docs/screenshots/desktop.png)
### Mobile App Shell — Floating Bottom Dock
![Mobile App Shell — Floating Bottom Dock](docs/screenshots/mobile.png)

## Highlights

- **Signature Visual Identity:** Obsidian Prism Studio (`liquid_glass` frosted skin, Caspian Aurora living wallpaper, faceted hexagonal prism crest)
- **6 Native Design Skins & Live App Icon Switcher:** Switch between *Atelier*, *Liquid Glass*, *OLED Noir*, *Editorial Paper*, *Cyber Prism*, and *Nordic Frost*, plus 6 custom handcrafted SVG app icons that update both the in-app chrome and live OS window/taskbar icon.
- **Living Wallpaper Engine:** GPU-accelerated animated mesh gradients with fine organic grain, 10 blended vector patterns, and custom photo wallpaper upload with blur/dimmer controls.
- **Zero-Telemetry Privacy Firewall:** Strict Rust host & RPC allow-lists, Ghost Mode (suppress read receipts & typing), anonymized device hashes, and live blocked-request audit drawer.
- **Client-Side Privacy Superpowers:**
  - Automatic **EXIF & GPS metadata stripping** on uploaded/pasted/dropped images
  - Local **Anti-Delete & Edit History Vault**
  - **Phishing & Link Guard** (strips UTM/Click-ID trackers, flags Punycode `xn--`, raw IPs, HTTP, and shorteners)
  - **Streamer Mode (`Alt+S`)**, **Spoiler Media Shield**, **Boss Key Decoy Screen (`Alt+X`)**, and **PIN Lock + Panic Wipe**
- **Power-User Productivity:** Command Palette (`Ctrl+K`), Local Bookmarks, per-chat Private Notes, Quick Snippets (`/trigger`), Scheduled Send queue, Markdown/JSON chat export, and in-chat media filters.
- **Universal Desktop + Mobile:** Resizable down to `340×440` for any aspect ratio, plus native Android APK packaging with floating bottom dock, swipe-to-reply, edge-swipe-back, and Mobile Security Hub.
- **Native Rubika VoiceChat & Live Hub:** WebRTC `RTCPeerConnection` VoiceChat with listen-only fallback, live mic hot-swap, and `web.rubika.ir` launcher.
- **Full Rubika Crypto & CDN Media:** AES/RSA session crypto, DC failover, inline photo/video/sticker/audio rendering, and Messenger / Rubino / Vitrin sections.

## Building From Source

### Prerequisites
- **Node.js 20+** and **Rust (stable)**
- On Linux: `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf`, `libssl-dev`
- For Android APKs: **JDK 17**, **Android SDK (Platform 34/36)**, **NDK r26+**, and `rustup target add aarch64-linux-android`

### Desktop Development & Release
```bash
npm install
npm run build
cd src-tauri && cargo build --release --features custom-protocol
```

### Android APK Build
```bash
./scripts/build-mobile.sh android
```

## Disclaimer
`Rubika Plus` is an **unofficial**, independent, open-source client for Rubika. It is not affiliated with or endorsed by Rubika.

## License
Released under the [MIT License](LICENSE).
