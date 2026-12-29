//! Read-only Google desktop OAuth. The catalog and playback workers have no
//! access to this session. Never log a callback, credential, or response body.
use aws_lc_rs::{
    digest,
    rand::{SecureRandom, SystemRandom},
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::Deserialize;
use serde_json::Value;
use std::{
    io::{Read, Write},
    net::TcpListener,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use url::Url;

const SCOPE: &str = "https://www.googleapis.com/auth/youtube.readonly";
type Result<T> = std::result::Result<T, &'static str>;
#[derive(Deserialize)]
struct Desktop {
    client_id: String,
    #[serde(default)]
    client_secret: String,
}
#[derive(Deserialize)]
struct Config {
    installed: Desktop,
}
pub struct Session {
    token: String,
    expires: Instant,
}
impl Session {
    pub fn remaining(&self) -> Duration {
        self.expires.saturating_duration_since(Instant::now())
    }
    pub fn expired(&self) -> bool {
        self.remaining().is_zero()
    }
    #[cfg(any(test, feature = "visual-test"))]
    pub fn fixture(lifetime: Duration) -> Self {
        Self {
            token: String::new(),
            expires: Instant::now() + lifetime,
        }
    }
}
fn nonce() -> Result<String> {
    let mut bytes = [0; 32];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| "Random source unavailable")?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}
fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(digest::digest(&digest::SHA256, verifier.as_bytes()))
}
fn config(file: &Path) -> Result<Desktop> {
    let bytes = std::fs::File::open(file)
        .map_err(|_| "Cannot open client file")?
        .take(32768);
    let data: Config =
        serde_json::from_reader(bytes).map_err(|_| "Choose a Google Desktop OAuth JSON file")?;
    validate(data.installed)
}

fn validate(client: Desktop) -> Result<Desktop> {
    let suffix = ".apps.googleusercontent.com";
    if !client.client_id.ends_with(suffix)
        || client.client_id.len() <= suffix.len()
        || client.client_id.len() > 256
        || !client
            .client_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b))
        || client.client_secret.len() > 512
        || !client.client_secret.bytes().all(|b| b.is_ascii_graphic())
    {
        return Err("Invalid desktop client");
    }
    Ok(client)
}
fn callback(request: &str, host: &str, state: &str) -> Option<Result<String>> {
    let mut lines = request.split("\r\n");
    let target = lines
        .next()?
        .strip_prefix("GET /?")?
        .strip_suffix(" HTTP/1.1")?;
    if !lines.any(|l| {
        l.split_once(':')
            .is_some_and(|(k, v)| k.eq_ignore_ascii_case("host") && v.trim() == host)
    }) {
        return None;
    }
    let mut received = None;
    let mut code = None;
    let mut denied = false;
    for (k, v) in url::form_urlencoded::parse(target.as_bytes()) {
        match k.as_ref() {
            "state" if received.is_none() => received = Some(v),
            "code" if code.is_none() => code = Some(v.into_owned()),
            "code" | "state" => return None,
            "error" => denied = true,
            _ => {}
        }
    }
    if received.as_deref() != Some(state) {
        return None;
    }
    if denied {
        return Some(Err("Google authorization cancelled"));
    }
    code.filter(|s| !s.is_empty() && s.len() < 4096).map(Ok)
}
fn listen(socket: TcpListener, host: &str, state: &str, cancel: &AtomicBool) -> Result<String> {
    socket
        .set_nonblocking(true)
        .map_err(|_| "Local listener unavailable")?;
    let until = Instant::now() + Duration::from_secs(180);
    while !cancel.load(Ordering::Relaxed) && Instant::now() < until {
        match socket.accept() {
            Ok((mut stream, addr)) if addr.ip().is_loopback() => {
                // On Windows an accepted socket can inherit nonblocking mode.
                // Wait for the complete request, including split TCP writes.
                if stream.set_nonblocking(false).is_err()
                    || stream
                        .set_read_timeout(Some(Duration::from_millis(650)))
                        .is_err()
                {
                    continue;
                }
                let mut input = [0; 8192];
                let mut n = 0;
                let deadline = Instant::now() + Duration::from_secs(2);
                while n < input.len()
                    && Instant::now() < deadline
                    && !cancel.load(Ordering::Relaxed)
                {
                    match stream.read(&mut input[n..]) {
                        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                        Ok(0) | Err(_) => break,
                        Ok(k) => n += k,
                    }
                    if input[..n].windows(4).any(|b| b == b"\r\n\r\n") {
                        break;
                    }
                }
                let Ok(request) = std::str::from_utf8(&input[..n]) else {
                    continue;
                };
                let result = request
                    .split_once("\r\n\r\n")
                    .and_then(|(head, _)| callback(head, host, state));
                let (status, body) = if result.is_some() {
                    ("200 OK", "Return to Prism. You can close this tab.")
                } else {
                    ("400 Bad Request", "Invalid request")
                };
                let _ = stream.set_write_timeout(Some(Duration::from_millis(300)));
                let reply = format!("HTTP/1.1 {status}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n{body}", body.len());
                let _ = stream.write_all(reply.as_bytes());
                let _ = stream.shutdown(std::net::Shutdown::Write);
                if let Some(code) = result {
                    return code;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(75))
            }
            _ => return Err("Local OAuth callback failed"),
        }
    }
    Err("Sign-in expired or cancelled")
}
fn authorization_url(client_id: &str, redirect: &str, state: &str, verifier: &str) -> Url {
    let mut url = Url::parse("https://accounts.google.com/o/oauth2/v2/auth").unwrap();
    url.query_pairs_mut().extend_pairs([
        ("client_id", client_id),
        ("redirect_uri", redirect),
        ("response_type", "code"),
        ("scope", SCOPE),
        ("state", state),
        ("access_type", "online"),
        ("prompt", "select_account"),
        ("code_challenge_method", "S256"),
        ("code_challenge", &challenge(verifier)),
    ]);
    url
}
#[derive(Clone)]
pub(crate) enum ClientSource {
    BuiltIn,
    Environment,
    File(std::path::PathBuf),
}

fn client_values(id: Option<&str>, secret: Option<&str>) -> Option<Desktop> {
    let client_id = id?.trim();
    if client_id.is_empty() {
        return None;
    }
    Some(Desktop {
        client_id: client_id.to_owned(),
        client_secret: secret.unwrap_or_default().trim().to_owned(),
    })
}

// Desktop apps are public clients. Only use a dedicated desktop client here.
// Never mix a release's optional secret with another deployment's client ID.
fn built_in() -> Option<Desktop> {
    client_values(
        option_env!("PRISM_GOOGLE_CLIENT_ID"),
        option_env!("PRISM_GOOGLE_CLIENT_SECRET"),
    )
}
fn environment() -> Option<Desktop> {
    client_values(
        std::env::var("PRISM_GOOGLE_CLIENT_ID").ok().as_deref(),
        std::env::var("PRISM_GOOGLE_CLIENT_SECRET").ok().as_deref(),
    )
}

pub(crate) fn configured_client() -> Option<ClientSource> {
    if cfg!(any(test, feature = "visual-test")) || *crate::SMOKE {
        return None;
    }
    if built_in().is_some() {
        return Some(ClientSource::BuiltIn);
    }
    if environment().is_some() {
        return Some(ClientSource::Environment);
    }
    let path = std::env::var_os("PRISM_GOOGLE_CLIENT_FILE")
        .map(std::path::PathBuf::from)
        .or_else(|| crate::config_dir().map(|p| p.join("google-desktop.json")))?;
    local_client(&path).then_some(ClientSource::File(path))
}

fn local_client(path: &Path) -> bool {
    path.is_absolute() && !path.to_string_lossy().starts_with(r"\") && path.is_file()
}
pub(crate) fn sign_in(source: ClientSource, cancel: &AtomicBool) -> Result<Session> {
    if cfg!(any(test, feature = "visual-test")) || *crate::SMOKE {
        return Err("Invalid desktop client");
    }
    let client = match source {
        ClientSource::BuiltIn => validate(built_in().ok_or("Invalid desktop client")?)?,
        ClientSource::Environment => validate(environment().ok_or("Invalid desktop client")?)?,
        ClientSource::File(path) if local_client(&path) => config(&path)?,
        ClientSource::File(_) => return Err("Invalid desktop client"),
    };
    authorize(
        client,
        cancel,
        |url| webbrowser::open(url.as_str()).map_err(|_| "Cannot open browser"),
        |form| {
            crate::catalog::agent()
                .post("https://oauth2.googleapis.com/token")
                .send_form(form)
                .map_err(|_| "Google token exchange failed")?
                .into_body()
                .with_config()
                .limit(32768)
                .read_json()
                .map_err(|_| "Invalid authorization response")
        },
    )
}
#[derive(Deserialize)]
struct TokenReply {
    access_token: String,
    expires_in: u64,
    token_type: String,
    scope: String,
}

// The browser and HTTP exchange are replaceable in local integration tests.
fn authorize(
    client: Desktop,
    cancel: &AtomicBool,
    open: impl FnOnce(&Url) -> Result<()>,
    exchange: impl FnOnce(Vec<(&str, &str)>) -> Result<TokenReply>,
) -> Result<Session> {
    let socket =
        TcpListener::bind(("127.0.0.1", 0)).map_err(|_| "Cannot start private callback")?;
    let host = socket
        .local_addr()
        .map_err(|_| "No local address")?
        .to_string();
    let redirect = format!("http://{host}/");
    let state = nonce()?;
    let verifier = nonce()?;
    let url = authorization_url(&client.client_id, &redirect, &state, &verifier);
    if cancel.load(Ordering::Relaxed) {
        return Err("Cancelled");
    }
    open(&url)?;
    let code = listen(socket, &host, &state, cancel)?;
    if cancel.load(Ordering::Relaxed) {
        return Err("Cancelled");
    }
    let mut form = vec![
        ("client_id", client.client_id.as_str()),
        ("redirect_uri", &redirect),
        ("grant_type", "authorization_code"),
        ("code", &code),
        ("code_verifier", &verifier),
    ];
    if !client.client_secret.is_empty() {
        form.push(("client_secret", &client.client_secret))
    }
    let res = exchange(form)?;
    if cancel.load(Ordering::Relaxed) {
        return Err("Cancelled");
    }
    if !res.token_type.eq_ignore_ascii_case("bearer")
        || !res.scope.split_whitespace().any(|v| v == SCOPE)
        || res.expires_in <= 15
        || res.access_token.is_empty()
        || !res.access_token.bytes().all(|b| b.is_ascii_graphic())
    {
        return Err("YouTube read permission missing");
    }
    Ok(Session {
        token: res.access_token,
        expires: Instant::now() + Duration::from_secs(res.expires_in.min(3600).saturating_sub(15)),
    })
}
#[derive(Clone, Default, PartialEq, Hash)]
pub enum View {
    #[default]
    Playlists,
    Likes,
    Home,
    History,
    Items(String),
}
pub struct Row {
    pub title: String,
    pub by: String,
    pub id: String,
}
#[derive(Default)]
pub struct Page {
    pub rows: Vec<Row>,
    pub next: Option<String>,
}
fn parse(data: Value, view: &View) -> Result<Page> {
    if !data["items"].is_array() || data.get("error").is_some() {
        return Err("Invalid library response");
    }
    let next = match data.get("nextPageToken") {
        None => None,
        Some(Value::String(token)) if !token.is_empty() && token.len() < 2048 => {
            Some(token.clone())
        }
        _ => return Err("Invalid library response"),
    };
    let rows = data["items"]
        .as_array()
        .into_iter()
        .flatten()
        .take(50)
        .filter_map(|item| {
            let s = &item["snippet"];
            let id = if matches!(view, View::Items(_)) {
                s.pointer("/resourceId/videoId")?.as_str()?
            } else {
                item["id"].as_str()?
            };
            if matches!(view, View::Playlists) {
                if id.is_empty()
                    || id.len() > 120
                    || !id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
                {
                    return None;
                }
            } else if !crate::catalog::valid(id) {
                return None;
            }
            let title = s["title"].as_str()?.trim();
            if title.is_empty()
                || (matches!(view, View::Items(_))
                    && matches!(title, "Private video" | "Deleted video")
                    && s.get("videoOwnerChannelId").is_none())
            {
                return None;
            }
            Some(Row {
                id: id.into(),
                title: title.chars().take(170).collect(),
                by: s["videoOwnerChannelTitle"]
                    .as_str()
                    .or_else(|| s["channelTitle"].as_str())
                    .unwrap_or("")
                    .chars()
                    .take(110)
                    .collect(),
            })
        })
        .collect();
    Ok(Page { rows, next })
}
pub fn fetch(session: &Session, view: &View, next: Option<&str>) -> Result<Page> {
    if session.expired() {
        return Err("Sign in again");
    }
    let (endpoint, key, value) = match view {
        View::Playlists => ("playlists", "mine", "true"),
        View::Home | View::History => return Err("Unavailable view"),
        View::Likes => ("videos", "myRating", "like"),
        View::Items(id) => ("playlistItems", "playlistId", id.as_str()),
    };
    let mut req = crate::catalog::agent()
        .get(format!(
            "https://youtube.googleapis.com/youtube/v3/{endpoint}"
        ))
        .header("Authorization", format!("Bearer {}", session.token))
        .query("part", "snippet")
        .query("maxResults", "50")
        .query(key, value);
    if let Some(page) = next {
        req = req.query("pageToken", page)
    }
    let data = req
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(401) => "Sign in again",
            ureq::Error::StatusCode(403) => {
                "Access denied. Check YouTube Data API access and quota."
            }
            ureq::Error::StatusCode(404) => "Playlist unavailable",
            ureq::Error::StatusCode(429) => "Too many requests",
            _ => "Could not load YouTube library",
        })?
        .into_body()
        .with_config()
        .limit(4_000_000)
        .read_json()
        .map_err(|_| "Invalid library response")?;
    parse(data, view)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn release_client_is_validated_without_browser_or_files() {
        let id = "fixture.apps.googleusercontent.com";
        assert!(client_values(None, Some("unused")).is_none());
        assert!(client_values(Some(" "), None).is_none());
        let client = validate(client_values(Some(id), None).unwrap()).unwrap();
        assert_eq!(client.client_id, id);
        assert!(client.client_secret.is_empty());
        assert!(validate(client_values(Some(id), Some("invalid\nvalue")).unwrap()).is_err());
        for bad in [
            ".apps.googleusercontent.com",
            "foreign.example",
            "https://fixture.apps.googleusercontent.com",
        ] {
            assert!(validate(client_values(Some(bad), None).unwrap()).is_err());
        }
    }

    #[test]
    fn test_build_never_uses_real_sign_in() {
        assert!(configured_client().is_none());
        assert!(sign_in(ClientSource::BuiltIn, &AtomicBool::new(false)).is_err());
        assert!(sign_in(ClientSource::Environment, &AtomicBool::new(false)).is_err());
    }

    #[test]
    fn authorization_is_browser_only_and_read_only() {
        let url = authorization_url(
            "fixture.apps.googleusercontent.com",
            "http://127.0.0.1:50221/",
            "roundtrip",
            "test-verifier",
        );
        assert_eq!(url.host_str(), Some("accounts.google.com"));
        assert_eq!(url.scheme(), "https");
        let fields: std::collections::HashMap<_, _> = url.query_pairs().collect();
        assert_eq!(fields["scope"], SCOPE);
        assert_eq!(fields["access_type"], "online");
        assert_eq!(fields["prompt"], "select_account");
        assert_eq!(fields["redirect_uri"], "http://127.0.0.1:50221/");
        assert_eq!(fields["state"], "roundtrip");
        assert_eq!(fields["code_challenge_method"], "S256");
        assert!(!url.as_str().contains("test-verifier"));
        assert!(!fields.contains_key("client_secret"));
    }
    #[test]
    fn only_expected_redirect() {
        let request = "GET /?state=x&code=abc%2Fdef HTTP/1.1\r\nHost: 127.0.0.1:5143";
        let host = "127.0.0.1:5143";
        assert_eq!(callback(request, host, "x").unwrap().unwrap(), "abc/def");
        assert!(callback(request, host, "y").is_none());
        assert!(callback(request, "localhost", "x").is_none());
        assert!(callback(&request.replace("code=", "state=x&code="), host, "x").is_none());
        assert!(callback(&request.replace("code=", "error="), host, "x")
            .unwrap()
            .is_err());
        assert_eq!(nonce().unwrap().len(), 43);
        assert_ne!(nonce().unwrap(), nonce().unwrap());
    }
    #[test]
    fn local_redirect_must_match_and_can_be_cancelled() {
        use std::net::TcpStream;
        let socket = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = socket.local_addr().unwrap();
        let host = addr.to_string();
        let worker =
            std::thread::spawn(move || listen(socket, &host, "expected", &AtomicBool::new(false)));
        for (state, status) in [("other", "400"), ("expected", "200")] {
            let mut client = TcpStream::connect(addr).unwrap();
            client
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            write!(
                client,
                "GET /?state={state}&code=fixture HTTP/1.1\r\nHost: {addr}\r\n\r\n"
            )
            .unwrap();
            let mut response = String::new();
            client.read_to_string(&mut response).unwrap();
            assert!(response.starts_with(&format!("HTTP/1.1 {status}")));
            assert!(response.contains("Cache-Control: no-store"));
            assert!(!response.contains("fixture"));
        }
        assert_eq!(worker.join().unwrap().unwrap(), "fixture");
        let socket = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        assert!(listen(socket, "", "", &AtomicBool::new(true)).is_err());
    }
    #[test]
    fn split_loopback_headers_wait_for_the_host_line() {
        let socket = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = socket.local_addr().unwrap();
        let worker = std::thread::spawn(move || {
            listen(
                socket,
                &addr.to_string(),
                "expected",
                &AtomicBool::new(false),
            )
        });
        let mut stream = std::net::TcpStream::connect(addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        stream
            .write_all(b"GET /?state=expected&code=fixture HTTP/1.1\r\n")
            .unwrap();
        std::thread::sleep(Duration::from_millis(125));
        stream
            .write_all(format!("Host: {addr}\r\n\r\n").as_bytes())
            .unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).unwrap();
        assert!(reply.starts_with("HTTP/1.1 200 OK"));
        assert!(!reply.contains("fixture"));
        assert_eq!(worker.join().unwrap().unwrap(), "fixture");
    }
    #[test]
    fn browser_to_session_roundtrip_without_credentials() {
        use std::cell::RefCell;
        let cancel = AtomicBool::new(false);
        for scope in [SCOPE, "unrelated"] {
            let fields = RefCell::new(std::collections::HashMap::new());
            let client = Desktop {
                client_id: "fixture.apps.googleusercontent.com".into(),
                client_secret: "placeholder".into(),
            };
            let session = authorize(
                client,
                &cancel,
                |url| {
                    let mut query = fields.borrow_mut();
                    query.extend(
                        url.query_pairs()
                            .map(|(k, v)| (k.into_owned(), v.into_owned())),
                    );
                    let redirect = Url::parse(&query["redirect_uri"]).unwrap();
                    assert_eq!(redirect.host_str(), Some("127.0.0.1"));
                    let host = format!("127.0.0.1:{}", redirect.port().unwrap());
                    let mut browser = std::net::TcpStream::connect(&host).unwrap();
                    write!(
                        browser,
                        "GET /?state={}&code=example HTTP/1.1\r\nHost: {}\r\n\r\n",
                        query["state"], host
                    )
                    .unwrap();
                    Ok(())
                },
                |form| {
                    let a: std::collections::HashMap<_, _> = form.into_iter().collect();
                    let b = fields.borrow();
                    assert_eq!(a["redirect_uri"], b["redirect_uri"]);
                    assert_eq!(a["client_id"], b["client_id"]);
                    assert_eq!(a["code"], "example");
                    assert_eq!(a["grant_type"], "authorization_code");
                    assert_eq!(challenge(a["code_verifier"]), b["code_challenge"]);
                    Ok(TokenReply {
                        token_type: "Bearer".into(),
                        scope: scope.into(),
                        expires_in: 7200,
                        access_token: "stub".into(),
                    })
                },
            );
            if scope == SCOPE {
                let linked = session.unwrap();
                assert!(!linked.expired());
                assert!(linked.remaining() <= Duration::from_secs(3600));
            } else {
                assert!(session.is_err());
            }
        }
    }
    #[test]
    fn account_rows_are_typed() {
        let page = parse(
            serde_json::json!({"items":[{"id":"PL_example","snippet":{"title":"Weekend"}},{"id":"https://bad","snippet":{"title":"Invalid"}}],"nextPageToken":"more"}),
            &View::Playlists,
        ).unwrap();
        assert_eq!(page.rows.len(), 1);
        assert_eq!(page.next.as_deref(), Some("more"));
        let page = parse(
            serde_json::json!({"items":[{"snippet":{"resourceId":{"videoId":"123456789_0"},"title":"Test"}}]}),
            &View::Items("PL_example".into()),
        ).unwrap();
        assert_eq!(page.rows[0].id, "123456789_0");
    }

    #[test]
    fn likes_and_items_only_use_valid_video_ids() {
        let data = serde_json::json!({"items":[
            {"id":"like_000001","snippet":{"title":"  Live set  ","channelTitle":"Artist"}},
            {"id":"bad/url","snippet":{"title":"Bad link"}},
            {"id":"like_000002","snippet":{"title":" "}}
        ],"nextPageToken":"page+two/="});
        let page = parse(data, &View::Likes).unwrap();
        assert_eq!(page.rows.len(), 1);
        assert_eq!(page.rows[0].title, "Live set");
        assert_eq!(page.rows[0].by, "Artist");
        assert_eq!(page.next.as_deref(), Some("page+two/="));
        let data = serde_json::json!({"items":[
            {"id":"ignored","snippet":{"title":"Live","resourceId":{"videoId":"video_00001"},"videoOwnerChannelTitle":"Singer","channelTitle":"Owner"}},
            {"snippet":{"title":"Deleted video","resourceId":{"videoId":"video_00002"}}}
        ]});
        let page = parse(data, &View::Items("PL_sample".into())).unwrap();
        assert_eq!(page.rows.len(), 1);
        assert_eq!(page.rows[0].id, "video_00001");
        assert_eq!(page.rows[0].by, "Singer");
    }

    #[test]
    fn malformed_pages_are_not_empty_libraries() {
        for data in [
            serde_json::json!({"error":{"code":403}}),
            serde_json::json!({"items":[],"nextPageToken":12}),
            serde_json::json!({"items":{}}),
        ] {
            assert!(parse(data, &View::Playlists).is_err());
        }
        assert!(parse(serde_json::json!({"items":[]}), &View::Likes)
            .unwrap()
            .rows
            .is_empty());
    }
}
