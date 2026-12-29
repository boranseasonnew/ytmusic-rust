# Prism

[English](README.md) · [Türkçe](README.tr.md)

Prism is a Windows desktop player for local audio and the YouTube Music catalog. **2.0.0-alpha.4 is a prerelease.** For the stable app, see [ytmusic-rust 1.1.0](https://github.com/boranseasonnew/ytmusic-rust/releases/tag/v1.1.0).

[Download for Windows x64](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v2.0.0-alpha.4/Prism-2.0.0-alpha.4-Windows-x64.exe) · [Release notes](https://github.com/boranseasonnew/ytmusic-rust/releases/tag/v2.0.0-alpha.4) · [SHA-256](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v2.0.0-alpha.4/SHA256SUMS.txt)

## Play your first track

1. Open the EXE and drag an audio file into **My music**. This portable build is unsigned.
2. Open the sliders beside the volume control. Try **Slowed**, **Daycore**, **Nightcore** or **Sped up**. Choose a speed from 0.5× to 2×, shift pitch by up to an octave, adjust bass or pick a reverb room.
3. Turn on **Remember for this song** to recall that sound next time. Other songs use the general settings. **Reset sound** returns the controls to their defaults.
4. A dot under the repeat icon takes its color from the artwork. Click again to turn repeat off and continue through the queue.

![Sample playlists beside Prism’s sound controls, per-song setting and repeat indicator](docs/prism-sound.png)

*The screenshot uses local test data.*

## Search, playlists and lyrics

- Press **Ctrl+K** to search. Use the arrows to move through suggestions, tracks, artists and albums. Press **Enter** to select or **Esc** to dismiss. Live suggestions send your query to YouTube Music after two characters. You can turn them off in **Settings → Privacy**.
- Use **Edit playlist** to tag local lists. Find them by entering a tag such as `#gece` in Playlists. Use **Ctrl+F** inside a list to filter its tracks. **Ctrl+Z** can undo the most recent local removal for eight seconds.
- Click the microphone or press **Ctrl+L** to open lyrics. Drop an LRC, SRT or VTT file, click a timed line to seek, scroll to browse and resume following the track. **Esc** returns to the previous view.
- Press **Q** for the queue, **Ctrl+M** for the mini player, **Ctrl+,** for settings or **Ctrl+Shift+P** for commands. **Alt+Left / Right** navigates between pages.

## Accounts and limitations

The sign-in window and embedded player require WebView2. Sign in through Google. If the window stays open, use **Return to Prism** or **Ctrl+Enter** to check the library. A failed refresh preserves the previous list and filter. Create and edit account playlists in the official Music editor.

When a direct request is refused, Prism can open Music inside the main window. You may need to press play there. Embedded Music controls its own audio. Prism effects, lyric timing and automatic queue progression are unavailable there. Playback after a real track refusal, personal library retrieval and live Discord artwork remain unverified.

Discord sharing starts off each session. Previewing a cover sends nothing. To send public catalog artwork, enable session sharing and the artwork URL permission. Local files, account-library selections and embedded playback stay private.

[Native guide](native/README.md) · [Test report in Turkish](native/TESTING.tr.md) · [Privacy](docs/PRIVACY.md)

## Build from source

For Windows, install Rust, MSVC, the Windows SDK, Node.js and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
git clone --branch v2.0.0-alpha.4 https://github.com/boranseasonnew/ytmusic-rust.git
cd ytmusic-rust
npm ci
npm test
cargo test --locked --release --manifest-path native/Cargo.toml --lib
cargo test --locked --release --features custom-protocol
cargo build --locked --release --features custom-protocol
```

The executable is `target/release/ytmusic-rust.exe`. Launch with `--mini` for the mini player or `--studio` for Studio. The separate `visual-test` feature is for local QA only.

Prism is an independent project by **boranseason**. It is unaffiliated with Google and YouTube. [GPL-3.0-only](LICENSE).
