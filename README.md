# Prism and ytmusic-rust

[English](README.md) · [Türkçe](README.tr.md)

| Version | Platform | Download |
| --- | --- | --- |
| **ytmusic-rust 1.1.0** · Stable | Windows, Linux, macOS | [Stable packages](https://github.com/boranseasonnew/ytmusic-rust/releases/tag/v1.1.0) |
| **Prism 2.0.0-alpha.4** · Prerelease | Windows x64 | [Portable EXE](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v2.0.0-alpha.4/Prism-2.0.0-alpha.4-Windows-x64.exe) · [SHA-256](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v2.0.0-alpha.4/SHA256SUMS.txt) |

## Try Prism 2.0

Play local files and explore the YouTube Music catalog in one window. Search with **Ctrl+K**, open synced lyrics with the microphone and save speed, pitch, bass and reverb for individual songs. A dot under the repeat icon picks up the color of the artwork.

This unsigned preview requires WebView2 for sign-in and embedded playback. Playback after a real 403 refusal, personal library retrieval and live Discord artwork remain unverified. Prism sound effects do not apply to embedded Music playback.

[Release notes](https://github.com/boranseasonnew/ytmusic-rust/releases/tag/v2.0.0-alpha.4) · [Usage and build guide](https://github.com/boranseasonnew/ytmusic-rust/blob/v2.0.0-alpha.4/README.md) · [Test report in Turkish](https://github.com/boranseasonnew/ytmusic-rust/blob/v2.0.0-alpha.4/native/TESTING.tr.md)

![Prism sound controls with sample playlists](https://raw.githubusercontent.com/boranseasonnew/ytmusic-rust/v2.0.0-alpha.4/docs/prism-sound.png)

## ytmusic-rust 1.1.0

The downloads, features and build instructions below describe the stable version on this branch.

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

Upgrading from 1.0.0? Install the package above once. For later releases, open **Patches → Desktop → Check for updates**. Windows x64 can download and run the installer after confirmation. Linux and macOS check versions only.

## Features

- **Session recovery.** Remember repeat, shuffle and volume. Opt in to restoring the queue and playback position.
- **Synced lyrics.** Load LRC, SRT or WebVTT or enable LRCLIB lookup. Click a line to seek and save timing corrections per track. The ≈ mark means estimated timing.
- **Mini player.** Compact player with repeat and seek preview.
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

- **On this device.** Preferences, saved queues and per-track lyric offsets stay in webview storage that YouTube Music can read. Queue saving is off by default.
- **What gets shared.** If enabled, LRCLIB, SponsorBlock, Return YouTube Dislike, Last.fm, ListenBrainz and Discord receive track information or identifiers. Listening history may be public. Manual update checks contact GitHub.
- **Accounts and sign-in.** **Accounts using the same profile can see the same saved queue.** Discord consent also applies across accounts in that profile. Keep credentials and exported queues private. Google may reject embedded sign-in. Review [data flows, logs and security warnings](docs/PRIVACY.md) before enabling integrations.

## Disclaimer

ytmusic-rust is not affiliated with, endorsed by or sponsored by YouTube or Google.
