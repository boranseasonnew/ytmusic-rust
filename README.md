# ytmusic-rust

An independent YouTube Music desktop client built with Rust and Tauri. It opens [YouTube Music](https://music.youtube.com/) in your system webview and adds a searchable Patches panel, playback controls, and a tray menu. Playback requires an internet connection.

[Download a build](#download) · [Build from source](#build-from-source) · [Türkçe hızlı başlangıç](#türkçe-hızlı-başlangıç)

## Download

Open the latest successful [Desktop packages](https://github.com/boranseasonnew/ytmusic-rust/actions/workflows/desktop.yml) run, then download the artifact for your system and extract the ZIP.

| System | Artifact | Installer |
| --- | --- | --- |
| Windows x64 | `ytmusic-rust-windows-x64` | Run the NSIS `.exe` |
| Linux x64 | `ytmusic-rust-linux-x64` | Install the `.deb` or make the `.AppImage` executable and run it |
| macOS Apple silicon | `ytmusic-rust-macos-arm64` | Open the `.dmg` and drag the app into Applications |
| macOS Intel | `ytmusic-rust-macos-x64` | Open the `.dmg` and drag the app into Applications |

These are development builds without a distribution signing certificate or Apple notarization. Your operating system may display a publisher warning or block the app under its security settings. Linux tray behavior varies by desktop environment.

## Features

- Searchable Patches panel in 21 languages, with automatic device language detection and a manual selection.
- Optional SponsorBlock, filtering for known advertising domains, and automatic clicks on available Skip buttons. Some ads may still play.
- Floating glass player bar, appearance controls, and an always-on-top mini player.
- Repeat, shuffle, volume, playback speed, A–B looping, configurable seeking, and sleep timer.
- Optional queue and position restoration, local `.lrc` lyrics, and settings import and export.
- Audio equalizer, stereo balance, and mono mode on compatible webviews.
- System tray playback controls and optional Discord Rich Presence when a Discord application ID is supplied through `YTMUSIC_DISCORD_ID`.

Click **Patches** in the lower-right corner or press `Ctrl` + `Alt` + `P`. Press `Esc` to close the panel. With the app focused, `Ctrl` + `Alt` + `M` toggles the mini player.

The app follows your device language by default. Select a language next to the search field to override the panel language. Unsupported locales fall back to English. The tray follows the device language and the YouTube Music website has its own language preferences.

## Build from source

Install Rust stable, Node.js 24 with npm, and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform. On Windows, use the MSVC Rust toolchain, Visual Studio C++ Build Tools, the Windows SDK, and WebView2. On macOS, install the Xcode command-line tools. On Ubuntu 22.04, install the development and packaging dependencies below.

```sh
sudo apt-get update
sudo apt-get install -y build-essential libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libfuse2 patchelf xdg-utils gstreamer1.0-tools gstreamer1.0-plugins-good gstreamer1.0-plugins-bad gstreamer1.0-libav
```

From the repository root, install the Node dependencies and run the desktop app in development mode.

```sh
npm ci
npm run tauri -- dev
```

To run the Rust and playback simulation tests and create installers for your current platform, use these commands.

```sh
cargo test --locked
npm test
npm run tauri -- build
```

Tauri writes the installers under `target/release/bundle/`. The GitHub Actions workflow runs the Windows, Linux, Apple silicon, and Intel Mac builds in parallel. Run it manually from the Actions tab or by pushing project changes to `main`.

## Privacy and compatibility

- App preferences and optional queue history are stored in the webview's `music.youtube.com` local storage. The site can read data in that origin, and changing YouTube accounts within the same webview profile can expose the same stored queue to the new session. Queue history is off by default. Turning it off clears saved queue and position data.
- Enabling SponsorBlock sends the current video's hash prefix to the public SponsorBlock service. Enabling Discord Rich Presence shares listening activity with the running Discord client.
- Playback integration uses YouTube Music's internal interfaces, including the `STATE_STORE_TOKEN` approach inspected in [ytmdesktop](https://github.com/ytmdesktop/ytmdesktop). Upstream changes can break patches. Google may reject sign-in from embedded webviews.

This project has no official affiliation with YouTube or Google.

## Türkçe hızlı başlangıç

1. [Desktop packages](https://github.com/boranseasonnew/ytmusic-rust/actions/workflows/desktop.yml) sayfasındaki en son başarılı çalışmayı aç. **Artifacts** bölümünden işletim sistemine uygun arşivi indir ve çıkart.
2. Windows’ta `.exe` kurulum dosyasını çalıştır. Linux’ta `.deb` paketini kur veya `.AppImage` dosyasına çalıştırma izni ver. macOS’ta işlemcine uygun `.dmg` dosyasını aç ve uygulamayı Applications klasörüne taşı.
3. Sağ alttaki **Yamalar** düğmesine tıkla veya `Ctrl` + `Alt` + `P` tuşlarına bas. `Esc` paneli kapatır. `Ctrl` + `Alt` + `M` mini oynatıcıyı açıp kapatır.

Sıra kaydı varsayılan olarak kapalıdır. Açarsan sıradaki parçalar ve isteğe bağlı oynatma konumu YouTube Music’in WebView içindeki yerel depolamasında tutulur. Kaydı kapattığında bu veriler silinir.

Kaynak koddan çalıştırmak için [gerekli araçları](https://v2.tauri.app/start/prerequisites/) kur, ardından proje kökünde `npm ci` ve `npm run tauri -- dev` komutlarını çalıştır.
