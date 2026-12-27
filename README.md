# ytmusic-rust

ytmusic-rust is an independent YouTube Music desktop client that uses Rust, Tauri and your system webview to stream music on Windows, Linux and macOS.

![The Patches panel showing a floating player preview and appearance controls with demo data](docs/patches.png)

## Download

[Turkish guide](README.tr.md) · [Release notes](https://github.com/boranseasonnew/ytmusic-rust/releases/tag/v1.1.0) · [SHA-256 checksums](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v1.1.0/SHA256SUMS.txt)

| Platform | Download 1.1.0 | Installation |
| --- | --- | --- |
| Windows x64 | [Setup EXE](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v1.1.0/ytmusic-rust_1.1.0_x64-setup.exe) | Run the installer. |
| Linux x64 | [DEB](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v1.1.0/ytmusic-rust_1.1.0_amd64.deb) or [AppImage](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v1.1.0/ytmusic-rust_1.1.0_amd64.AppImage) | Install the DEB or make the AppImage executable. |
| macOS Apple silicon | [Apple silicon DMG](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v1.1.0/ytmusic-rust_1.1.0_aarch64.dmg) | Drag the app to Applications. |
| macOS Intel | [Intel DMG](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v1.1.0/ytmusic-rust_1.1.0_x64.dmg) | Drag the app to Applications. |

**These builds have no distribution signing certificate or Apple notarization.** Your OS may warn about the publisher or block the app. Playback requires an internet connection. Linux tray support varies by desktop.

Upgrading from 1.0.0? Install the package above once. For later releases, open **Patches → Desktop → Check for updates**. Windows x64 can download and run the installer after confirmation. Linux and macOS check versions only. The Windows updater uses [ytmusic-rust_1.1.0_x64-setup.exe.sig](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v1.1.0/ytmusic-rust_1.1.0_x64-setup.exe.sig) for verification. You only need the EXE for manual installation.

## Features

- **Session recovery.** Remember repeat, shuffle and volume. Opt in to restoring the queue and playback position.
- **Synced lyrics.** Load LRC, SRT or WebVTT or enable LRCLIB lookup. Click a line to seek and save timing corrections per track. The ≈ mark means estimated timing.
- **Mini player.** Cycle repeat beside volume, preview a seek time and see buffered audio in the compact player.
- **Audio controls.** Change volume over the artwork, loop a passage or use the ten-band equalizer on compatible webviews.
- **Ad filtering.** Filter supported player responses and known ad hosts. SponsorBlock is optional. Some ads may still play.
- **Customizable interface.** Search Patches in 21 languages and choose what appears in Discord Rich Presence.

[Feature guide](docs/FEATURES.md) · [Known limitations](docs/FEATURES.md#limitations)

## Shortcuts

Focus the app first. You can also open **Patches** from the sliders icon in the top toolbar.

| Shortcut | Action |
| --- | --- |
| `Ctrl + Alt + P` / `Esc` | Open or close Patches / dismiss the panel |
| `Ctrl + Alt + M` | Toggle the mini player |
| `Shift + ←` / `Shift + →` | Seek backward / forward |
| `Shift + ↑` / `Shift + ↓` | Raise / lower player volume |
| `Shift + M` | Mute or restore audio |
| `Shift + R` / `Shift + S` | Cycle repeat mode / toggle shuffle |
| `Shift + A` / `Shift + B` / `Shift + X` | Mark the loop start / end / clear the loop |

## Build from source

Install stable Rust, Node.js 24 with npm and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). See [platform setup](docs/FEATURES.md#platform-setup) for the Windows, macOS and Ubuntu dependencies.

```sh
git clone https://github.com/boranseasonnew/ytmusic-rust.git
cd ytmusic-rust
npm ci
npm run tauri -- dev
```

Stop the development app before running the tests and building a package.

```sh
npm test
cargo test --locked
npm run tauri -- build
```

Local installers go to `target/release/bundle/`. The project uses [GPL-3.0-only](LICENSE).

## Privacy

YouTube Music can read preferences and saved queues in its webview storage. **Accounts using the same profile can see the same saved queue.** Queue saving is off by default. Optional LRCLIB, SponsorBlock, Return YouTube Dislike, Last.fm, ListenBrainz and Discord integrations share track information or identifiers. Listening history may be public. Discord sharing requires consent and applies across accounts in the same profile. Manual update checks contact GitHub. Keep credentials and exported queues private. Google may reject embedded sign-in. Review [data flows, logs and security warnings](docs/PRIVACY.md) before enabling integrations.

## Disclaimer

ytmusic-rust is not affiliated with, endorsed by or sponsored by YouTube or Google.
