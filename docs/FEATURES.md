# Feature guide

[README](../README.md) · [Privacy and security](PRIVACY.md) · [Türkçe](../README.tr.md)

## Patches

Click the sliders icon in the top toolbar, use the tray menu or press `Ctrl + Alt + P`. Search for a setting or choose a category. Press `Esc` to close the panel.

The panel follows the device language by default and falls back to English. The selector next to search overrides the panel language. The tray uses the device language. YouTube Music manages the website language separately.

## Compact player

Enable **Appearance → Compact floating player** or press `Ctrl + Alt + M` for the mini window. The repeat control beside volume cycles through off, all and one. A small 1 marks single-track repeat. Enable **Remember repeat mode** to keep it across launches. Hover over the progress bar to preview the destination, then click or drag to seek. The lighter secondary segment shows the end of the buffered range containing the playhead when available.

Scroll over artwork for a background-free volume indicator. The keyboard and mute controls retain their usual panel. **Rotate artwork** is optional and stops when playback pauses, animations are disabled or performance mode is on.

## Playback and sessions

- **Player** remembers repeat and shuffle independently. Set playback speed, seek interval, pause after each track or loop a passage with `Shift + A` and `Shift + B`. Clear the loop with `Shift + X`.
- **Session and queue** can save the current queue and playback position. Enable **Save queue** before leaving the app. Choose **Resume queue** in the next session or enable **Play queue at startup**. This can start audio automatically and takes priority over the selected start page. Accounts sharing this profile can see the saved queue.
- **Sleep timer** pauses after a preset interval or at the end of the current track. Timers last for the current session.
- **Volume** changes the player volume when you scroll over the artwork or video. Each step is five percentage points by default. Hold Shift for one point. Middle-click or use `Shift + M` to mute and restore. You can reverse the direction, change the step, hide the indicator or enable scrolling across the player bar. System volume stays unchanged.
- **Equalizer** provides ten bands, three presets, stereo balance and mono mixing. Start a compatible track before enabling effects. The audio graph is opt-in per session and rejects encrypted or cross-origin media sources.

**Queue files.** Export the current queue to JSON or load a previously exported file in Session and queue. Import stages the tracks for review. Choose Resume queue to start playback. The limit is 1,000 entries and 1 MiB. Queue files contain track metadata and IDs only.

**Fade in and out.** Enable the equalizer for the session to apply a fade of up to ten seconds at each end of a compatible stream. The player still loads one stream at a time.

**Local files.** Open Local files from the system tray. Add audio files you own, then click a track or press play. Adjust the crossfade from zero to twelve seconds. The two local players overlap for at most half of the outgoing track. Format support depends on the webview. The local window and YouTube Music have independent controls. Pause streaming first to avoid simultaneous playback. Closing the main window also closes the local player.

## Synced lyrics

Open **Patches → Lyrics** and load a local LRC, SRT or WebVTT file or opt in to automatic matching. Open the song view and select **Lyrics**. The current line scrolls into view. You can click a line to seek, scroll manually to pause tracking for 4.5 seconds, or turn off following and blur independently. Karaoke highlighting fills the current word from left to right with a soft glow. Enhanced LRC word or syllable timestamps control the fill when present. For ordinary line cues, the app estimates the timing from word lengths and the next line. It cannot hear or align vocals. SRT and WebVTT use cue starts only. Performance mode disables the continuous frame loop and glow. Use the timing slider to correct a constant offset. With no timed match, version 1.1.0 can animate plain lyrics locally using estimated times marked ≈. Turn off timing estimates to keep plain text. When the site disables its own tab but synced data exists, click Lyrics in the same location. The floating overlay is now optional and stays hidden while the synced panel is visible.

Enable **Timing per track** to use a separate offset for each track instead of the global offset. New tracks start at zero. Turning it off deletes saved corrections and restores the global value. Parenthesized lines use smaller type and empty timed lines show dots.

## Appearance and navigation

| Panel | Options |
| --- | --- |
| Appearance | Floating glass bar, compact dock, rounded artwork, album colors, tint, width, opacity and blur |
| Glass menus | Menu blur, opacity and background dimming |
| Navigation | Start on Home, Explore or Library. Hide selected navigation entries, the sidebar or Cast. |
| Home | Hide Shorts, podcasts, category suggestions, horizontal shelves or grids. Use compact album cards. |
| Performance | Control app animations independently of system motion settings. Performance mode disables app transitions and blur. Switching it off restores the previous animation preference. |
| Desktop | Toggle playback shortcuts, use a smaller toolbar icon, clean selected links or copy the current track link. |
| Backup | Export and import patch preferences and EQ levels as JSON. The import keeps local choices for queue saving, automatic playback, online lyrics, SponsorBlock and dislike lookup. |

Use `Ctrl + Alt + M` to switch between the main window and the always-on-top mini player. You can also start the executable with `--mini`. In the mini player or compact dock, drag the title left for the next track or right for the previous one. Use the speaker button to mute or restore audio.

## Filtering and integrations

**Ads** filters known advertising hosts and removes ad fields from supported player responses. Separate controls hide promotions, click visible Skip buttons and mute remaining ads. The counters include filtered requests and metadata fields. They do not count unique ads. Ads embedded in the stream may still play.

**SponsorBlock** skips matching sponsored segments and optionally non-music segments. It requires a network request and depends on community coverage.

**Discord Rich Presence** requires the Discord desktop client and activity sharing. In 1.0.0 set `YTMUSIC_DISCORD_ID` before launch. Starting with 1.1.0 a default public application ID is included. Choose whether to share when playback starts for the first time. The app remembers the choice. Change it in Patches → Discord Rich Presence or from the tray. The optional environment variable overrides the built-in ID. The app clears activity on pause and includes playback timestamps when duration is available. It uses the largest supported queue thumbnail or a YouTube video thumbnail for the cover. Under Patches → Discord Rich Presence, turn off artwork or timestamps or remove common title suffixes such as (Official Video) and - Topic. See [what gets shared](PRIVACY.md#optional-services).

**[Return YouTube Dislike](https://returnyoutubedislike.com/)** displays estimated dislikes next to the normal rating controls when available. You can show dislikes as a percentage of total ratings. The compact dock omits the badge. See Patches for both counts. The app sends no votes.

**Listening history.** Configure your own credentials in the environment before launching the desktop process. Each service requires a separate opt-in from the native tray on each launch. The Scrobbling panel shows the switches' state. Missing credentials disable the corresponding tray entry.

| Service | Required environment variables |
| --- | --- |
| [ListenBrainz](https://listenbrainz.org/profile/) | `YTMUSIC_LISTENBRAINZ_TOKEN` |
| [Last.fm](https://www.last.fm/api/authentication) | `YTMUSIC_LASTFM_KEY`, `YTMUSIC_LASTFM_SECRET`, `YTMUSIC_LASTFM_SESSION` |

For online tracks longer than 30 seconds, the player counts active listening time up to half the duration or four minutes, whichever comes first. Pauses, ads and seek jumps do not count. Submissions are attempted once per play. There is no offline retry queue or built-in token sign-in. Read [privacy and security](PRIVACY.md) before enabling these services.

## Sign-in and account switching

Sign in from YouTube Music or use **Google · YouTube Music** in the tray. The app opens a separate sign-in window without player patches, using the same webview profile. Returning to Music closes it and reloads the main window. If Google stalls after you complete sign-in, close just the sign-in window to refresh Music. This also interrupts current playback. Google may reject embedded sign-in.

## Limitations

- Playback depends on YouTube Music’s internal interfaces, including the `STATE_STORE_TOKEN` approach studied in [ytmdesktop](https://github.com/ytmdesktop/ytmdesktop). Upstream changes can break playback, queue restoration or patches.
- Queue restoration depends on available tracks and the site's queue service. Google may reject embedded sign-in. Linux tray behavior depends on the desktop environment.
- YouTube Music streaming requires a connection. This build does not export streamed audio or download songs for offline playback. Local playback requires your own files.
- TODO: Verify interactive sign-in and account switching with a real account, and test installed builds on Linux and both Mac architectures.
- In signed-out headless Edge tests, the same 186-second track stalled near 60 seconds with and without patches. A separate Windows WebView2 test build played through 94 seconds and buffered the full track. The cause of the headless stall is unknown.

## Updates from 1.1.0

Choose Patches → Desktop → Check for updates. Checking is manual. The app compares the latest stable GitHub release to the running version. On Windows x64, choose Download and install to download a signed setup package, check its Ed25519 signature and launch the installer. Playback stops during installation. Linux and macOS can check versions only. Version 1.0.0 has no built-in updater, so upgrading it requires a manual installation.

The Windows updater uses the detached signature `ytmusic-rust_1.1.0_x64-setup.exe.sig` for the 1.1.0 installer. The signature covers the exact filename, a newline and the installer bytes. Manual installation requires only the EXE. The project signature does not provide a Windows publisher certificate.

## Platform setup

Install Rust stable, Node.js 24 with npm, and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform. On Windows, use the MSVC Rust toolchain, Visual Studio C++ Build Tools, the Windows SDK, and WebView2. On macOS, install the Xcode command-line tools. On Ubuntu 22.04, install the development and packaging dependencies below.

```sh
sudo apt-get update
sudo apt-get install -y build-essential libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libfuse2 patchelf xdg-utils gstreamer1.0-tools gstreamer1.0-plugins-good gstreamer1.0-plugins-bad gstreamer1.0-libav
```

Follow the [build instructions](../README.md#build-from-source). `npm test` runs the session simulation. With Microsoft Edge installed, `npm run test:browser` runs the offline browser suite using local fixtures. The [packaging workflow](../.github/workflows/desktop.yml) builds four targets in parallel. Run it manually or push project changes to `main`. Markdown-only pushes are ignored.
