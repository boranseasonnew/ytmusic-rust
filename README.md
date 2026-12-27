# ytmusic-rust

ytmusic-rust is an independent YouTube Music desktop client that uses Rust, Tauri and your system webview to stream music on Windows, Linux and macOS.

![The Patches panel showing a floating player preview and appearance controls with demo data](docs/patches.png)

## Download

[Turkish guide](README.tr.md) · [Desktop packages](https://github.com/boranseasonnew/ytmusic-rust/actions/workflows/desktop.yml)

Sign in to GitHub, open a successful workflow run, download the matching artifact and extract the ZIP. Artifacts expire after seven days.

| Platform | Artifact | Installation |
| --- | --- | --- |
| Windows x64 | `ytmusic-rust-windows-x64` | Run the NSIS `.exe` installer. |
| Linux x64 | `ytmusic-rust-linux-x64` | Install the `.deb` or make the `.AppImage` executable and run it. |
| macOS Apple silicon | `ytmusic-rust-macos-arm64` | Open the `.dmg` and drag the app to Applications. |
| macOS Intel | `ytmusic-rust-macos-x64` | Open the `.dmg` and drag the app to Applications. |

**These development builds have no distribution signing certificate or Apple notarization.** Your OS may warn about the publisher or block the app. Playback requires an internet connection. Linux tray support varies by desktop.

## Features

- **Session recovery.** Remember repeat, shuffle and volume. Opt in to restoring the queue and playback position.
- **Synced lyrics.** Load an LRC file or enable LRCLIB lookup. Click a line in the Lyrics tab to seek.
- **Mini player.** Keep playback controls on top and adjust the floating bar’s size, color and blur.
- **Audio controls.** Change volume over the artwork, loop a passage or use the ten-band equalizer on compatible webviews.
- **Ad filtering.** Filter supported player responses and known ad hosts. SponsorBlock is optional. Some ads may still play.
- **Customizable interface.** Search Patches in 21 languages, choose a start page and control animations independently of system settings.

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

YouTube Music can read preferences and saved queues in its webview storage. **Accounts using the same profile can see the same saved queue.** Queue saving is off by default. Optional LRCLIB, SponsorBlock and Discord integrations share track information or identifiers. Google may reject embedded sign-in. Review [data flows, logs and security warnings](docs/PRIVACY.md) before enabling integrations.

## Disclaimer

ytmusic-rust is not affiliated with, endorsed by or sponsored by YouTube or Google.
