# Privacy and security

## Prism 2.0 native preview

- By default the Home screen requests public YouTube Music suggestions and cover images. Disable startup suggestions in Settings → Privacy. Public catalog queries, artist, playlist and album requests go to YouTube Music. Artwork comes from selected Google and YouTube image hosts. When live suggestions are enabled (default), typing two or more characters sends the search text to YouTube Music after a short pause. Disable this option in Settings → Privacy. Recent queries are kept only in memory. The public service may supply a temporary visitor identifier used in process memory.
- Selecting a track, playing a list or queuing a track may contact YouTube and its media servers. The next two items may be prepared in advance. The audio buffer and decoder state stay in RAM. Playback never imports browser cookies or passes a Google access token to the catalog or audio worker.
- In the Windows Inline build, New playlist and Edit playlist open the official service in a separate editor. For a manually selected track, a direct playback denial can load the official Music page in the main window using the same PrismAccount profile. This requests the track using the signed-in profile and may affect listening history. Only the editor receives the playlist ID via a process pipe. The site can log activity, update listening history or change your playlists when you use its controls. Prism never submits playlist edits on your behalf. The app requests a fresh library view when the editor closes normally. If refreshing fails, it can retain previously displayed rows in memory. Close the official player before switching profiles or signing out. Local queue and playback position are separate.
- In the Windows account build, a short-lived WebView2 process opens Google sign-in with a dedicated PrismAccount profile. WebView2 can persist this session locally. Prism does not read credentials, cookies or form contents. Returning from sign-in requests your playlists, even if you closed the account panel. A manual return requests the same check. Cancel closes the window without requesting the library. Get playlists, Liked videos and selecting a list request the relevant pages in that same profile. The reader looks at rendered music links and returns up to 300 IDs, titles, artist names and cover URLs, plus the visible profile photo URL and display name via a process pipe. When a profile photo is present, loading the library also requests Music home recommendations. History and likes are requested on selection. The app requests images from allowed Google and YouTube image hosts. Profile and shelf information stays in memory. The optional web-start.json flag enables library requests when Prism starts, including after a restart. It defaults to off. It never runs on the sign-in page. Account lists stay in memory. Selected tracks can remain in the current player or queue. The Windows sign-out action asks to clear this dedicated profile’s local site data. It leaves the system browser and older web client alone.
- Developer-configured builds may use browser OAuth with PKCE, youtube.readonly and a loopback callback instead. Tokens stay in memory. Disconnecting this flow drops the local session and leaves the Google grant in place. [Manage access at Google](https://myaccount.google.com/connections).
- Favorites, custom playlists and their public metadata and artwork links are local JSON. History is opt-in and retains up to 100 distinct public tracks. Disabling and confirming clears the history. Queue restoration is also opt-in and saves local paths and position at normal exit. EQ and timing preferences are keyed per track. Session navigation may retain previous track metadata in memory even with persistent history off. Native settings use the existing `ytmusic-rust-native` profile. People using the same OS profile can read these files.
- My music indexes only selected files. Local metadata and embedded pictures are read on device. Enabling the library restore option stores up to 500 local paths in preferences. Disable it and exit normally to stop retaining the library paths. The playback queue restore setting is independent.
- Automatic timed lyrics lookup is off by default. Enabling it or choosing the one-time lookup sends the online title and artist to LRCLIB. Translations come from local files. Discord sharing is off at startup. Only public catalog tracks are eligible. Display text and optional timestamps go to the desktop Discord client when session sharing is enabled. Including a validated public artwork URL requires separate session consent and the Cover setting. A cover URL may identify a track. Neither permission is restored at launch.
- Track-to-file links are stored locally by ID only when library restore is enabled. Selecting an account track can send the ID to the public player service. Account entries are excluded from automatic online lyrics lookup, Discord presence and local listening history. Linked local files use normal local playback preferences. The historical web client is documented separately below for 1.1.0.

- Per-song sound settings in preferences.json use a numeric key derived from the local path or catalog ID. This key is a lookup aid, not encryption. Turning off Remember for this song removes the entry on the next normal save. Local playlist tags are saved with the playlist. If you explicitly save an account item as a local favorite or playlist entry, the local copy retains an account-source flag that excludes it from presence and automatic history.

## Classic webview (1.1.0)

[README](../README.md) · [Feature guide](FEATURES.md) · [Türkçe](../README.tr.md)

## Before installing

These builds have no distribution signing certificate or Apple notarization. Your operating system may display a publisher warning or block the app. A successful build does not establish the publisher’s identity or verify runtime behavior on your machine.

## YouTube Music and Google sign-in

The desktop client opens the live YouTube Music site in a system webview. YouTube and Google receive normal website requests and manage authentication. Google may reject embedded sign-in. The separate Google window uses the same webview profile as the music window, with no player patches injected into the sign-in window.

Closing the sign-in window reloads the main player and interrupts playback. Switching accounts does **not** create a separate local profile. Never post passwords, verification codes, cookies, session tokens or unredacted account screenshots in issues.

## Local data

| Data | Storage and visibility |
| --- | --- |
| Patch preferences | The app writes preferences to local storage under `music.youtube.com`. The site can read data stored in that origin. |
| Queue and position | Queue history is **off by default**. Enabling it stores track IDs, titles, artists, selected track and optionally the playback position. **Another account using the same webview profile can see the saved queue.** Turning queue saving off clears saved queue and position data. This does not clear Google account history. |
| Lyrics | Local LRC, SRT and VTT files are read into memory. Online matches are cached in memory for the current page. |
| Settings backup | Settings JSON exports contain patch preferences and equalizer band levels. The app does not include the saved queue, sign-in cookies or passwords in the export. Treat exported preferences as personal data. |

**Queue exports are separate.** They contain video IDs, track titles, artist names and selection state. Anyone with a copy can read them. Turning off queue saving does not erase files you exported. Loading a file and resuming sends track IDs to YouTube Music.

**Local audio** opens in a separate local webview with network connections blocked by its page policy. File names and temporary playback URLs are held for the session. The local player does not scrobble. Files you choose through the online lyrics and backup controls are handled in the YouTube Music page context. Use only files you trust.

## Optional services

| Feature | What leaves the device |
| --- | --- |
| Automatic lyrics | Off by default. [LRCLIB](https://lrclib.net/) receives the track title and artist and can see your IP address. The client checks track duration locally when available. |
| SponsorBlock | Off by default. [SponsorBlock](https://sponsor.ajay.app/) receives the first four hexadecimal characters of the video ID’s SHA-256 hash and the requested categories. The service can see your IP address. A short hash prefix is not a guarantee of anonymity. |
| [Return YouTube Dislike](https://returnyoutubedislike.com/) | Off by default. Enabling it sends the full video ID to returnyoutubedislikeapi.com, which can see your IP. Estimated counts are cached in page memory. |
| ListenBrainz and Last.fm | Off by default. Each enabled service receives the title, artist, estimated start time and authentication details over HTTPS. It can see your IP and may publish your history according to your account settings. |
| Discord Rich Presence | When configured and enabled, the app sends the track title (plus artist, playback timestamps and the public cover URL, which may include the video ID starting with 1.1.0) to the running Discord desktop client over local IPC. Discord can display listening activity to others according to your account settings. |

**Protect your credentials.** Rust reads scrobbling credentials from process environment variables. The app does not return them to the music page or include them in backups. Environment variables are not a secure vault. Other processes or inherited environments may expose them. Never put secrets in the repository, screenshots, issues or commands saved to shell history. While a tray switch is on, code running on the music origin can request submissions of track metadata to that service under your account. The app restricts destinations and rate limits submissions. Turn sharing off before switching accounts. Disabling it cannot recall submissions already sent.

Filtering selected requests and removing tracking parameters from copied links cannot stop all advertising, tracking or service-side history. YouTube Music’s internal interfaces may change and break patches.

## Updates and Discord configuration in 1.1.0

Opening the update checker contacts GitHub, which receives your IP address and the updater user agent. Windows setup downloads require confirmation. Package signatures are checked against the public key bundled in the app. This does not replace Windows publisher signing. Downloaded installers may remain in the local app data updates folder.

Starting in 1.1.0, the first playback asks whether to share listening activity. The choice is saved in the local app data file `discord-sharing` and applies to all accounts in this app profile. If you opt in, future playback automatically updates your Discord activity while Discord is running. You can turn this off in Patches → Discord Rich Presence or the tray. Check Discord activity privacy settings. The app uses a built-in public Application ID. No token or client secret is needed.

The optional per-track lyric timing setting stores up to 200 video IDs and offsets in YouTube Music webview storage. Accounts sharing the profile and scripts on the site can read those entries. Disable the setting to delete them. Discord artwork and timestamps can be turned off separately. Cleaning titles does not anonymize listening activity.

## Diagnostic logs

On Windows, open `%LOCALAPPDATA%\app.ytmusicrust.desktop\navigation.log` for elapsed time, event type and site category. One prior session is kept as `navigation.previous.log`. The logger excludes full links, form data, cookies and account names.

The app writes up to 300 event rows per run. Check the log before sharing it. A navigation event can reveal when you opened the app or tried to sign in, even without account names.

## Prism 2.0 için gizlilik

Genel öneriler ve arama sorguları YouTube Music’e gider. Canlı önerileri ve başlangıçta öneri yüklemeyi Ayarlar → Gizlilik bölümünden kapatabilirsin. Google oturumu ayrı PrismAccount profilinde kalabilir. Dahili Music oynatıcısı bu profili kullandığı için hesap geçmişin etkilenebilir. Liste düzenleme penceresi hizmetin kendi sayfasıdır.

Discord izni her oturumda kapalı başlar. Genel katalogdan başlık ve sanatçı paylaşmak için oturum izni gerekir. Kapak bağlantısı ayrıca izin ister. Yerel dosyalar, hesap kitaplığı seçimleri ve gömülü oynatma paylaşılmaz. Önceden gönderilmiş veriler izin kapatıldığında geri alınamaz.

Şarkıya özel ses ayarları, dosya yolundan veya katalog kimliğinden türetilen sayısal bir anahtarla yerelde saklanır. Anahtar şifreleme sağlamaz. Etiketler yerel listede kalır. Kendi seçiminle kaydettiğin hesap parçaları yerel favorilerde veya listelerde tutulabilir. Otomatik söz arama varsayılan olarak kapalıdır. Tek seferlik çevrimiçi söz araması başlık ve sanatçıyı LRCLIB’e gönderir.

## 1.1.0 için Türkçe gizlilik ve güvenlik uyarıları

YouTube Music, kendi alanındaki yerel tercihleri ve kayıtlı sırayı okuyabilir. **Aynı profilde hesap değiştirirsen yeni hesap önceki sırayı görebilir.** Otomatik söz araması ve SponsorBlock varsayılan olarak kapalıdır. LRCLIB şarkı ve sanatçı adını, SponsorBlock video kimliğinin SHA-256 özetinin ilk dört onaltılık karakterini ve kategori seçimini alır. İki hizmet de IP adresini görebilir. 1.0.0 sürümünde Discord paylaşımı için YTMUSIC_DISCORD_ID gerekir. 1.1.0 sürümünde uygulama kimliği hazırdır. İlk oynatmada izin verirsen şarkı, sanatçı, oynatma süresi ve video kimliğini içerebilen kapak adresi Discord’a iletilir. Seçim aynı profildeki tüm hesaplarda geçerlidir. Yamalar → Discord Rich Presence veya sistem tepsisi üzerinden kapatabilirsin.

Sıra yedeği parça kimliklerini, başlıkları, sanatçıları ve seçili parçayı içerir. Dosyayı gizli tut. Return YouTube Dislike açıksa video kimliğinin tamamı hizmete gider. Last.fm ve ListenBrainz sistem tepsisinden ayrı ayrı açılır. Parça adı, sanatçı ve tahmini başlangıç zamanı gönderilir. Bu hizmetler IP adresini görebilir, dinleme geçmişin herkese açık olabilir. Ortam değişkenlerindeki anahtarları paylaşma. Paylaşım açıkken müzik sayfasındaki kod hesabın adına kayıt isteyebilir. Hesap değiştirmeden önce paylaşımı kapat. [Kurulum](FEATURES.md) · [Gizlilik](PRIVACY.md)

Giriş penceresini kapatmak oynatmayı keser. Windows’ta gezinme olayları `%LOCALAPPDATA%\app.ytmusicrust.desktop\navigation.log` dosyasına yazılır. Parola, doğrulama kodu veya çerez paylaşma. YouTube Music değişiklikleri yamaları bozabilir ve bazı reklamlar oynayabilir.

Güncelleme kontrolünde GitHub IP adresini ve güncelleyici bilgisini görür. Kurulum dosyaları yerel uygulama verilerinde kalabilir. Şarkıya özel zamanlama açıksa en fazla 200 video kimliği ve zaman kayması aynı profilde saklanır. Ayarı kapatınca bu kayıtlar silinir.
