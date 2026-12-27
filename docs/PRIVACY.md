# Privacy and security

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
| Lyrics | Local LRC files are read into memory. Online matches are cached in memory for the current page. |
| Settings backup | JSON exports contain patch preferences. The app does not include the saved queue, sign-in cookies or passwords in the export. Treat exported preferences as personal data. |

## Optional services

| Feature | What leaves the device |
| --- | --- |
| Automatic lyrics | Off by default. [LRCLIB](https://lrclib.net/) receives the track title and artist and can see your IP address. The client checks track duration locally when available. |
| SponsorBlock | Off by default. [SponsorBlock](https://sponsor.ajay.app/) receives the first four hexadecimal characters of the video ID’s SHA-256 hash and the requested categories. The service can see your IP address. A short hash prefix is not a guarantee of anonymity. |
| Discord Rich Presence | When configured and enabled, the app sends the track title to the running Discord desktop client over local IPC. Discord can display listening activity to others according to your account settings. |

Filtering selected requests and removing tracking parameters from copied links cannot stop all advertising, tracking or service-side history. YouTube Music’s internal interfaces may change and break patches.

## Diagnostic logs

On Windows, open `%LOCALAPPDATA%\app.ytmusicrust.desktop\navigation.log` for elapsed time, event type and site category. One prior session is kept as `navigation.previous.log`. The logger excludes full links, form data, cookies and account names.

The app writes up to 300 event rows per run. Check the log before sharing it. A navigation event can reveal when you opened the app or tried to sign in, even without account names.
