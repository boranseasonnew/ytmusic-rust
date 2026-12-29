# Prism 2.0.0-alpha.4

The Windows Inline build reads your visible Music avatar and playlist shortcuts after sign-in. Loading the library at launch is opt-in. The native library reader is read-only. You can open the official Music page from the library to create or edit playlists with your own permissions. On Windows, denied requests for a selected track can open the official player within the main Prism window. Use Back to leave the embedded player. Local positions and lyrics are independent.

Prism opens a native Rust Home screen using egui, rodio and Symphonia. The Windows account build comes from the workspace root with the studio and custom-protocol features. On Windows, WebView2 handles sign-in, account pages and the embedded player. Building the native crate alone omits this helper. Neither build uses yt-dlp.

## Search and library

Use Ctrl+K, then type a title or artist. The dropdown combines recent searches from this session with public suggestions, tracks, artists and albums. Navigate with the arrow keys, Enter and Escape. Click a suggestion to search, an artist to browse or a track to play. Disable live suggestions in Settings → Privacy to use local matches while typing. Press Enter to submit a full search. You can also paste a public YouTube playlist URL. Search results can be saved as local playlists.

Use Alt+Left and Alt+Right to restore a previous page, including search results, filters and scroll position. Ctrl+F filters the current online list without making a new request. Sorting keeps the stored playlist order intact. Home supports artwork and compact views. Artist cards use a catalog portrait or initials. Recommendation shelves favor artwork that is missing from other visible sections.

Open the ⋮ menu to save favorites, queue a track, play it next or edit playlists. Local playlists support renaming, reordering and tags. Edit a list and type comma-separated tags, then use # plus a tag in Playlists. Listening history is opt-in and keeps the most recent 100 unique tracks. Local favorites, history and playlists are separate from a Google account. A playlist can hold 300 items, but Play all loads at most the current track and 100 following items. The queue prepares at most two upcoming decoders.

## Playback and sign-in

Public playback is experimental. A successful response needs an explicit HTTPS AAC/MP4 stream of known length up to 32 MiB. Playback uses a memory buffer. On failure, retry or link your own local file to the track ID. Login requirements and playback restrictions remain in force. A public speech test does not establish catalog-wide availability.

Ctrl+Shift+P opens a local command search for settings, navigation, queue actions and local playlist titles. Ctrl+Z restores the most recently removed local favorite, playlist item or playlist for eight seconds. A subsequent edit can invalidate undo.

The Windows account build opens the service’s own sign-in window in a separate PrismAccount profile. Authentication pages receive no injected scripts. The library helper reads rendered playlist and track links from the requested YouTube Music page in that profile. A bounded process pipe returns up to 300 deduplicated IDs, titles, artist labels and image URLs per page, plus an available account display name and avatar URL. The UI shows only the rows the page actually renders. Lazy pagination, embedded sign-in restrictions or site changes may prevent collection. Closing the account panel during login leaves the login window running. Prism requests the library on a Music redirect even when the panel was dismissed. On Windows, Return to Prism or Ctrl+Enter closes a stuck login window and checks the library. This does not establish an OAuth session.

An optional developer-supplied [Google desktop OAuth](https://developers.google.com/identity/protocols/oauth2/native-app) client selects browser PKCE with youtube.readonly instead. Set PRISM_GOOGLE_CLIENT_ID and optional PRISM_GOOGLE_CLIENT_SECRET as a pair at build or launch. Desktop clients are public, so never embed web app or confidential credentials. Local developer configuration via PRISM_GOOGLE_CLIENT_FILE is also supported. End users are never asked for files. Neither mode gives the audio worker session credentials. Verify Google sign-in with a real account and review [YouTube developer policies](https://developers.google.com/youtube/terms/developer-policies) before distribution.

## Studio

Click the artwork in the bottom player to enter Studio. Without a selected track it shows a silent timing demo. Automatic LRCLIB lookup for online tracks is opt-in. Shift-click a lyric to save a timing correction of up to five seconds in either direction.

## Try it

1. Choose **Dosya aç** and select one or more local files. The first opens paused in Studio and plays immediately from Home. Space toggles playback. Use **Sıra** or Q to edit the queue.
2. Put a matching cover and lyrics beside the file. For `Example.flac`, use `Example.jpg`, `Example.enhanced.lrc`, `Example.lrc`, `Example.srt` or `Example.vtt`. Choose another file with **LRC**. Enhanced LRC uses inline timestamps. With only line timestamps, word timing is estimated. Prefix a second voice with `v2:` after the line timestamp.
3. For a second language, supply a matching timed file such as `Example.tr.lrc`. Select the language or load a file in **Ayarlar → Şarkı sözleri**. Lines match within half a second. There is no network translation.
4. Click a line to seek. Right-click the first and last lines to repeat a section. Right-click the same line twice to repeat just that line. Clear the range with ×. Scrolling through the lyrics pauses tracking for 25 seconds.
5. Use **Ctrl + M** for the compact window, **Odak** for lyrics only and **F11** for full screen. **Ctrl + comma** opens settings. On Windows, optional Ctrl + Alt + P, N and M control play/pause, next and mini mode. Registration can fail if another app owns a shortcut.

6. In Lyrics, choose word highlighting or line highlighting, turn softening on or off, tint a second voice and move the active line. Move the pointer to the top to reveal hidden controls. Manual online lookup sends artist and title to LRCLIB once. Automatic lookup stays disabled until enabled.
7. Drop up to 500 local tracks into My music. Album covers in matching files take priority over embedded PNG/JPEG art. Timed text files take priority over embedded timed lyrics. Removing an entry keeps the original audio. Drop a single LRC, SRT or VTT file onto the main window to attach lyrics to the current track. The microphone or Ctrl+L toggles the animated inline lyrics pane. The sidebar hides while search and transport controls stay visible. The gear opens lyrics settings. Escape dismisses the pane. Clicking the artwork still opens Studio. Remembering library paths and restoring the playback queue are separate opt-ins.

## Audio and appearance

- Open the sliders in the dock or search settings for **Reverb**. Choose Slowed, Daycore, Nightcore or Sped up. Adjust speed from 0.5× to 2×, transpose up to 12 semitones in either direction, toggle pitch preservation, boost bass and blend three reverb spaces. The native mixer processes the sound. WebView2 playback uses its own controls.
- Choose **Remember for this song** for an individual override. Turn it off to remove the override and restore the general sound. A colored dot under the repeat button indicates an active loop. Click again to cancel repeat, remaining plays or an active A–B region.

- The waveform is computed locally from decoded samples. Hide the waveform to use a plain bar. Turning waveform display off stops analysis. Choose a flat, vocal, bass or live preset. The equalizer saves bass, midrange, treble and gain per file. Positive gain can cause clipping.
- Play count includes the current pass. A–B looping takes priority and crossfade resumes on the last pass. A zero-second fade queues tracks without an intentional pause. Codec padding may still be audible. Crossfade is limited to 12 seconds and half of each track. The queue supports up to 100 upcoming files.
- Local theme files contain a name, two RGB background colors and an RGB accent. Use the RGB editor to create a palette or export a preset to see the JSON format. There is no hosted catalog. Windows backdrop materials depend on system support.
- Navigation is available in 21 languages with English fallback. Some advanced settings and errors use English or Turkish. Global shortcuts and backdrop materials are Windows-specific. Linux and macOS runtime checks are pending.

## Privacy

- App preferences, the theme gallery, Discord card text and EQ settings are local. Enabling **Sırayı ve konumu hatırla** stores paths and position on normal exit. Turn it off and close normally to rewrite preferences without the queue. Access to those files is needed on restart.
- Discord sharing is off on startup. Public track metadata and optional timing require a session opt-in. Sending a validated public cover URL also requires Cover and session artwork consent. Activity excludes local files, account-library selections and embedded playback. An IPC acknowledgement cannot prove that Discord rendered the image.
- Use trusted files. This preview does not import login cookies. For the online app, read [the existing privacy and security warnings](../docs/PRIVACY.md).

## Development

Build the combined app from the repository root using `cargo build --locked --release --features custom-protocol`. On Linux install the ALSA development headers in addition to the Tauri prerequisites. The following commands are for the standalone native player.

Run `cargo test --locked --release` and `cargo build --locked --release` from this directory. The optional `visual-test` feature is for local QA only. It renders the silent demo and writes four PNG files to the working directory. Do not distribute the test build. The optional --public-covers and --search-test flags exercise public metadata only. Run either regular binary with --native-smoke-test to exercise Home, Studio and Settings with no profile or startup catalog request.

Design references include [Aeri's entrance timing](https://github.com/grapedjuice/aeri/blob/v0.5.1/src/ui/arrive.rs), [lyric motion](https://github.com/grapedjuice/aeri/blob/v0.5.1/src/ui/karaoke.rs) and [theme parameters](https://github.com/grapedjuice/aeri/blob/v0.5.1/src/preset.rs). This is an independent player. It is unaffiliated with Aeri, Google and YouTube.
