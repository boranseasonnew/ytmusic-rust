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
- Filter ad metadata from supported player responses and block known ad hosts. Hide ad surfaces, mute detected ads and click available Skip buttons as fallbacks. SponsorBlock is optional. Ads embedded in a media stream may still play.
- Floating glass player bar, appearance controls, and an always-on-top mini player.
- Repeat, shuffle, volume, playback speed, A–B looping, configurable seeking, and sleep timer.
- Optional queue and position restoration, local `.lrc` lyrics, optional LRCLIB search, line and timed-word highlighting, adjustable lyric timing, and settings import and export.
- Audio equalizer, stereo balance, and mono mode on compatible webviews.
- System tray playback controls and optional Discord Rich Presence when a Discord application ID is supplied through `YTMUSIC_DISCORD_ID`.

Click the **Patches** sliders icon next to the Cast and account controls in the top toolbar or press `Ctrl` + `Alt` + `P`. Press `Esc` to close the panel. With the app focused, `Ctrl` + `Alt` + `M` toggles the mini player. Swipe or drag the track title left or right for next or previous. Scroll on the artwork or video to adjust the player by 5 percentage points. Hold Shift to adjust by 1 point, or middle-click to mute and restore. The **Volume** tab lets you customize the step, direction, indicator and wheel target. **Shift + M** and the speaker icon on the floating or mini player toggle mute. These controls do not change system volume.

The app follows your device language by default. Select a language next to the search field to override the panel language. Unsupported locales fall back to English. The tray follows the device language and the YouTube Music website has its own language preferences.

## Customization

- **Navigation** sets the start page and controls Home, Explore, Library, Upgrade and Cast visibility. An opted-in saved queue takes priority on startup.
- **Glass menus** sets blur, opacity and background dimming. **Home** can hide horizontal shelves and grids.
- **Desktop** can clean tracking parameters from selected links and copy a direct link to the current song. You can choose a youtube.com link.
- **Performance** controls app animations independently of the desktop motion preference. Performance mode disables app transitions and expensive blur, keeping your individual preferences for later.

## Synced lyrics

Open **Patches → Lyrics** and load a local LRC or opt in to automatic matching. Open the song view and select **Lyrics**. The current line scrolls into view. You can click a line to seek, scroll manually to pause tracking for 4.5 seconds, or turn off following and blur independently. Timed words light up if the file provides word timestamps. Without a match the original lyrics remain available. The floating overlay is now optional and stays hidden while the synced panel is visible.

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

## Sign-in and account switching

Sign in from YouTube Music or use **Google · YouTube Music** in the tray. The app opens a separate sign-in window without player patches, using the same webview profile. Returning to Music closes it and reloads the main window. If Google stalls after you complete sign-in, close just the sign-in window to refresh Music. This also interrupts current playback. Google may reject embedded sign-in.

On Windows, open `%LOCALAPPDATA%\app.ytmusicrust.desktop\navigation.log` for elapsed time, event type and site category. One prior session is kept as `navigation.previous.log`. The logger excludes full links, form data, cookies and account names.

## Privacy and compatibility

- Automatic lyrics are off by default. Enabling them sends the title and artist of the current track to [LRCLIB](https://lrclib.net/). Matches are checked against track duration when available. Local LRC files stay in memory. Word highlighting requires word timestamps.

- App preferences and optional queue history are stored in the webview's `music.youtube.com` local storage. The site can read data in that origin, and changing YouTube accounts within the same webview profile can expose the same stored queue to the new session. Queue history is off by default. Turning it off clears saved queue and position data.
- Enabling SponsorBlock sends the current video's hash prefix to the public SponsorBlock service. Enabling Discord Rich Presence shares listening activity with the running Discord client.
- Playback integration uses YouTube Music's internal interfaces, including the `STATE_STORE_TOKEN` approach inspected in [ytmdesktop](https://github.com/ytmdesktop/ytmdesktop). Upstream changes can break patches. Google may reject sign-in from embedded webviews.

This project has no official affiliation with YouTube or Google.

## Türkçe hızlı başlangıç

1. [Desktop packages](https://github.com/boranseasonnew/ytmusic-rust/actions/workflows/desktop.yml) sayfasındaki en son başarılı çalışmayı aç. **Artifacts** bölümünden işletim sistemine uygun arşivi indir ve çıkart.
2. Windows’ta `.exe` kurulum dosyasını çalıştır. Linux’ta `.deb` paketini kur veya `.AppImage` dosyasına çalıştırma izni ver. macOS’ta işlemcine uygun `.dmg` dosyasını aç ve uygulamayı Applications klasörüne taşı.
3. Üst çubukta profil ve yayın kontrollerinin yanındaki **Yamalar** simgesine tıkla veya `Ctrl` + `Alt` + `P` tuşlarına bas. `Esc` paneli kapatır. `Ctrl` + `Alt` + `M` mini oynatıcıyı açıp kapatır.

Giriş veya hesap değişiminden sonra Google ekranı takılırsa yalnızca giriş penceresini kapat. Ana pencere yenilenir. **Yamalar → Şarkı sözleri** altında yerel LRC dosyası açabilir veya parça ve sanatçı adını LRCLIB ile paylaşan otomatik aramayı etkinleştirebilirsin.

Kapak veya video üzerinde tekerleği kaydırarak sesi değiştir. Shift ile %1 adımlarla ayarlayabilirsin. Orta tık veya Shift + M sesi kapatıp açar. **Yamalar → Ses düzeyi** bölümünden adımı, yönü, göstergeyi ve oynatıcı çubuğunda kaydırmayı ayarlayabilirsin.

Şarkı ekranında sağdaki **Şarkı Sözleri** sekmesini seç. Senkronize sözler bulunursa etkin satır otomatik ilerler. Bir satıra tıklayarak ilgili saniyeye gidebilirsin. Elle kaydırınca takip 4,5 saniyeliğine durur. Zaman bilgisi yoksa YouTube’un kendi sözleri korunur. Kapak üzerindeki eski kutuyu istersen Yamalar’dan ayrıca açabilirsin.

Sıra kaydı varsayılan olarak kapalıdır. Açarsan sıradaki parçalar ve isteğe bağlı oynatma konumu YouTube Music’in WebView içindeki yerel depolamasında tutulur. Kaydı kapattığında bu veriler silinir.

Kaynak koddan çalıştırmak için [gerekli araçları](https://v2.tauri.app/start/prerequisites/) kur, ardından proje kökünde `npm ci` ve `npm run tauri -- dev` komutlarını çalıştır.
