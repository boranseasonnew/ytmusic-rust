//! Only accept complete audio URLs supplied by a successful public player response.
use super::*;
use crate::both;
use crate::stream::MEDIA_SIZE;

fn media_size(value: &Value) -> Option<usize> {
    let n = match value {
        Value::String(s) => s.parse().ok()?,
        _ => usize::try_from(value.as_u64()?).ok()?,
    };
    MEDIA_SIZE.contains(&n).then_some(n)
}

fn response_size(metadata: Option<usize>, header: Option<&str>) -> Option<usize> {
    let Some(header) = header else {
        return metadata;
    };
    let n = header.trim().parse::<usize>().ok()?;
    (MEDIA_SIZE.contains(&n) && metadata.is_none_or(|expected| n == expected)).then_some(n)
}

fn format(data: &Value) -> Result<(&str, Option<usize>), String> {
    match data
        .pointer("/playabilityStatus/status")
        .and_then(Value::as_str)
    {
        Some("OK") => {}
        Some("LOGIN_REQUIRED") => {
            return Err(both("Oynatıcı · Oturum gerekiyor.", "Player · Sign-in required.").into())
        }
        Some("UNPLAYABLE") => {
            return Err(both(
                "Oynatıcı · Parça bu istekte kullanılamıyor.",
                "Player · Track unavailable for this request.",
            )
            .into())
        }
        Some("CONTENT_CHECK_REQUIRED" | "AGE_CHECK_REQUIRED") => {
            return Err(both(
                "Oynatıcı · Music’te doğrulama gerekiyor.",
                "Player · Verification required in Music.",
            )
            .into())
        }
        Some("LIVE_STREAM_OFFLINE") => {
            return Err(both("Oynatıcı · Yayın çevrimdışı.", "Player · Stream offline.").into())
        }
        None => {
            return Err(both("Oynatıcı · Eksik yanıt.", "Player · Incomplete response.").into())
        }
        _ => {
            return Err(both(
                "Oynatıcı · Doğrudan oynatma kullanılamıyor.",
                "Player · Direct playback is unavailable.",
            )
            .into())
        }
    }
    ["adaptiveFormats", "formats"]
        .into_iter()
        .filter_map(|key| data["streamingData"][key].as_array())
        .flatten()
        .filter_map(|item| {
            let mime = item["mimeType"].as_str()?;
            let url = item["url"].as_str()?;
            let host = url.strip_prefix("https://")?.split('/').next()?;
            let len = match item.get("contentLength") {
                None | Some(Value::Null) => None,
                Some(value) => Some(media_size(value)?),
            };
            let mut fields = mime.split(';');
            let container = fields.next()?.trim();
            let codec = fields.find_map(|field| {
                let (name, value) = field.split_once('=')?;
                name.trim()
                    .eq_ignore_ascii_case("codecs")
                    .then(|| value.trim().trim_matches('"'))
            })?;
            if !host.ends_with(".googlevideo.com")
                || !host
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))
                || !container.eq_ignore_ascii_case("audio/mp4")
                || !matches!(
                    codec.to_ascii_lowercase().as_str(),
                    "mp4a" | "mp4a.40.2" | "mp4a.40.02"
                )
                || !item["drmFamilies"].is_null()
                || !item["drmTrackType"].is_null()
                || !item["signatureCipher"].is_null()
                || !item["cipher"].is_null()
            {
                return None;
            }
            let primary = item["audioTrack"]["audioIsDefault"]
                .as_bool()
                .unwrap_or(true);
            let bitrate = item["averageBitrate"]
                .as_u64()
                .or_else(|| item["bitrate"].as_u64())
                .unwrap_or(0);
            Some((url, len, primary, bitrate))
        })
        .max_by_key(|&(_, len, primary, bitrate)| (primary, len.is_some(), bitrate, len))
        .map(|(url, len, _, _)| (url, len))
        .ok_or_else(|| {
            both(
                "Oynatıcı · Desteklenen ses akışı yok.",
                "Player · No supported direct audio stream.",
            )
            .into()
        })
}

#[derive(Debug)]
pub(crate) enum Failure {
    Direct(String),
    Service(String),
}
impl Failure {
    pub(crate) fn message(self) -> String {
        match self {
            Self::Direct(s) | Self::Service(s) => s,
        }
    }
}
impl From<String> for Failure {
    fn from(s: String) -> Self {
        Self::Direct(s)
    }
}
impl From<&str> for Failure {
    fn from(s: &str) -> Self {
        Self::Direct(s.into())
    }
}
fn request_error(e: ureq::Error, media: bool) -> Failure {
    let stage = if media {
        both("Ses sunucusu", "Audio server")
    } else {
        both("Oynatıcı", "Player")
    };
    match e {
        ureq::Error::StatusCode(code @ (401 | 403)) => {
            Failure::Service(format!("{stage} · HTTP {code}"))
        }
        ureq::Error::StatusCode(429) => Failure::Direct(
            both(
                "İstek sınırı doldu. Biraz bekle.",
                "Rate limited. Try later.",
            )
            .into(),
        ),
        ureq::Error::StatusCode(code) => Failure::Direct(format!("{stage} · HTTP {code}")),
        _ => Failure::Direct(format!(
            "{stage} · {}",
            both("Bağlantı kurulamadı", "Connection failed")
        )),
    }
}
// Only keep the original server URL in memory until the request starts. In
// particular, don't derive Debug or include the URL in a user-facing error.
struct Source {
    url: String,
    len: Option<usize>,
    seconds: u64,
}
impl Source {
    fn expired(&self, now: u64) -> bool {
        url::Url::parse(&self.url)
            .ok()
            .and_then(|url| {
                url.query_pairs()
                    .find(|(k, _)| k == "expire")
                    .and_then(|(_, value)| value.parse::<u64>().ok())
            })
            .is_some_and(|until| until <= now)
    }
}

fn resolve(id: &str) -> Result<Source, Failure> {
    let http = agent();
    let visitor = VISITOR.lock().unwrap().clone();
    let mut req = http
        .post("https://www.youtube.com/youtubei/v1/player?prettyPrint=false")
        .header("X-YouTube-Client-Name", "101")
        .header("X-YouTube-Client-Version", "1.02")
        .header("Origin", "https://www.youtube.com");
    if !visitor.is_empty() {
        req = req.header("X-Goog-Visitor-Id", visitor.as_str())
    }
    let data: Value = req.send_json(json!({
        "context":{"client":{"clientName":"VISIONOS","clientVersion":"1.02","visitorData":visitor,"hl":"en","gl":"US"}},"videoId":id
    })).map_err(|e| request_error(e,false))?.into_body()
        .with_config().limit(3_000_000).read_json().map_err(|_|both("Oynatma yanıtı okunamadı","Could not read the player response"))?;
    let (url, len) = format(&data).map_err(Failure::Service)?;
    let seconds = data
        .pointer("/videoDetails/lengthSeconds")
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(300)
        .clamp(1, 3600);
    Ok(Source {
        url: url.to_owned(),
        len,
        seconds,
    })
}

fn acquire<T>(
    cancel: &AtomicBool,
    mut resolve: impl FnMut() -> Result<Source, Failure>,
    mut fetch: impl FnMut(&Source) -> Result<T, ureq::Error>,
    now: impl Fn() -> u64,
) -> Result<(T, Option<usize>), Failure> {
    // A denial is not evidence of expiry. Request metadata at most once more
    // when the server's own deadline has elapsed. Never modify the supplied URL.
    for _ in 0..2 {
        if cancel.load(Ordering::Relaxed) {
            return Err("İptal edildi".into());
        }
        let source = resolve()?;
        if cancel.load(Ordering::Relaxed) {
            return Err("İptal edildi".into());
        }
        if source.expired(now()) {
            continue;
        }
        match fetch(&source) {
            Ok(response) => return Ok((response, source.len)),
            Err(ureq::Error::StatusCode(403 | 410)) if source.expired(now()) => continue,
            Err(e) => return Err(request_error(e, true)),
        }
    }
    Err(Failure::Service(
        both(
            "Yenilenen ses bağlantısının da süresi dolmuş.",
            "The refreshed audio link has also expired.",
        )
        .into(),
    ))
}

// Exercise real error classification and retry policy without contacting any
// host. Used by visual QA and the private child-window smoke test only.
pub(crate) fn fixture_denial() -> Failure {
    let mut attempts = 0;
    let result = acquire(
        &AtomicBool::new(false),
        || {
            Ok(Source {
                url: "https://example.invalid/audio?expire=120".into(),
                len: None,
                seconds: 20,
            })
        },
        |_| {
            attempts += 1;
            Err::<(), _>(ureq::Error::StatusCode(403))
        },
        || 10,
    );
    assert_eq!(attempts, 1);
    result.unwrap_err()
}
pub(crate) fn audio(id: &str, cancel: Arc<AtomicBool>) -> Result<crate::stream::Network, Failure> {
    if !valid(id) {
        return Err("Geçersiz istek".into());
    }
    // A request deadline covers the body too. A metadata deadline here cut
    // off otherwise healthy audio downloads at exactly twelve seconds.
    let (response, len) = acquire(
        &cancel,
        || resolve(id),
        |source| {
            let http: ureq::Agent = ureq::Agent::config_builder()
                .https_only(true)
                .max_redirects(0)
                .timeout_connect(Some(Duration::from_secs(12)))
                .timeout_recv_response(Some(Duration::from_secs(15)))
                .timeout_global(Some(Duration::from_secs(source.seconds * 2 + 45)))
                .build()
                .into();
            http.get(source.url.as_str()).call()
        },
        || {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
        },
    )?;
    if cancel.load(Ordering::Relaxed) {
        return Err("İptal edildi".into());
    }
    if response.status() != 200 {
        return Err(both("Eksik ses yanıtı", "Incomplete audio response").into());
    }
    let header = response
        .headers()
        .get("content-length")
        .map(|h| h.to_str())
        .transpose()
        .map_err(|_| both("Geçersiz ses boyutu", "Invalid audio length"))?;
    let len = response_size(len, header).ok_or_else(|| {
        both(
            "Ses boyutu eksik veya beklenenden farklı.",
            "Missing or mismatched audio length.",
        )
    })?;
    let reader = response.into_body().into_reader();
    crate::stream::Network::start(reader, len, cancel).map_err(Failure::Direct)
}
#[test]
fn audio_only_formats_accept_numeric_or_header_lengths() {
    let url = "https://audio.googlevideo.com/file";
    let mut data = json!({"playabilityStatus":{"status":"OK"}, "streamingData":{"formats":[
        {"mimeType":"Audio/MP4; codecs = \"MP4A.40.2\"", "url":url, "contentLength":12000}
    ]}});
    assert_eq!(format(&data).unwrap(), (url, Some(12000)));
    data["streamingData"]["formats"][0]["contentLength"] = Value::Null;
    assert_eq!(format(&data).unwrap(), (url, None));
    assert_eq!(response_size(None, Some("12000")), Some(12000));
    assert_eq!(response_size(Some(12000), None), Some(12000));
    assert_eq!(response_size(Some(12000), Some("11999")), None);
    assert_eq!(response_size(None, None), None);
    assert_eq!(response_size(None, Some("33554433")), None);
    assert_eq!(response_size(Some(12000), Some("invalid")), None);
}

#[test]
fn prefers_primary_aac_and_rejects_protected_or_mixed_streams() {
    let url = "https://audio.googlevideo.com/main";
    let mut data = json!({"playabilityStatus":{"status":"OK"}, "streamingData":{"adaptiveFormats":[
        {"mimeType":"audio/mp4; codecs=mp4a.40.2", "url":url, "contentLength":"12000", "audioTrack":{"audioIsDefault":true}},
        {"mimeType":"audio/mp4; codecs=mp4a.40.2", "url":"https://audio.googlevideo.com/alt", "contentLength":"22000", "audioTrack":{"audioIsDefault":false}},
        {"mimeType":"video/mp4; codecs=mp4a.40.2", "url":url, "contentLength":"40000"},
        {"mimeType":"audio/mp4; codecs=mp4a.40.2", "url":url, "contentLength":"40000", "drmFamilies":["protected"]},
        {"mimeType":"audio/mp4; codecs=mp4a.40.2", "url":url, "contentLength":"40000", "signatureCipher":"unsupported"}
    ]}});
    assert_eq!(format(&data).unwrap(), (url, Some(12000)));
    data["streamingData"]["adaptiveFormats"][0]["contentLength"] = "invalid".into();
    data["streamingData"]["adaptiveFormats"][1]["contentLength"] = 0.into();
    assert!(format(&data).is_err());
}

#[test]
fn requires_playable_media() {
    let mut data = json!({"playabilityStatus":{"status":"LOGIN_REQUIRED"},"streamingData":{"adaptiveFormats":[{"mimeType":"audio/mp4; codecs=mp4a","contentLength":"12000","url":"https://a.googlevideo.com/file"}]}});
    assert!(format(&data).is_err());
    data["playabilityStatus"]["status"] = "OK".into();
    assert!(format(&data).is_ok());
    data["streamingData"]["adaptiveFormats"][0]["url"] =
        "https://a.googlevideo.com.test/file".into();
    assert!(format(&data).is_err());
}

#[test]
fn separate_access_denials_from_transport_errors() {
    for stage in [true, false] {
        for code in [401, 403] {
            assert!(
                matches!(request_error(ureq::Error::StatusCode(code),stage),Failure::Service(s) if s.contains(&code.to_string()))
            );
        }
        for code in [429, 500, 503] {
            assert!(matches!(
                request_error(ureq::Error::StatusCode(code), stage),
                Failure::Direct(_)
            ));
        }
    }
}

#[cfg(test)]
mod recovery {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn player_rejections_are_specific_but_never_echo_remote_text() {
        let mut reasons = std::collections::HashSet::new();
        for status in [
            "LOGIN_REQUIRED",
            "UNPLAYABLE",
            "AGE_CHECK_REQUIRED",
            "LIVE_STREAM_OFFLINE",
            "untrusted-service-value",
        ] {
            let packet =
                json!({"playabilityStatus":{"status":status,"reason":"private-service-string"}});
            let message = format(&packet).unwrap_err();
            assert!(!message.contains("private-service") && !message.contains("untrusted-service"));
            assert!(reasons.insert(message));
        }
        assert!(reasons.insert(format(&json!({})).unwrap_err()));
        assert!(reasons.insert(format(&json!({"playabilityStatus":{"status":"OK"}})).unwrap_err()));
    }

    fn sample(deadline: &str) -> Source {
        Source {
            url: format!("https://media.googlevideo.com/audio?test=fixture&expire={deadline}"),
            len: Some(1234),
            seconds: 15,
        }
    }

    #[test]
    fn never_fetch_expired_urls_and_stop_after_one_refresh() {
        let mut resolved = 0;
        let result = acquire(
            &AtomicBool::new(false),
            || {
                resolved += 1;
                Ok(sample("99"))
            },
            |_| -> Result<(), _> { panic!("attempted an expired URL") },
            || 100,
        );
        assert_eq!(resolved, 2);
        assert!(matches!(result, Err(Failure::Service(msg)) if !msg.contains("fixture")));
    }

    #[test]
    fn expiry_during_media_request_refreshes_only_once() {
        let now = Cell::new(99);
        let mut resolved = 0;
        let mut requests = 0;
        let result = acquire(
            &AtomicBool::new(false),
            || {
                resolved += 1;
                let mut s = sample(if resolved == 1 { "100" } else { "200" });
                s.len = Some(5000 + resolved);
                Ok(s)
            },
            |_| {
                requests += 1;
                if requests == 1 {
                    now.set(100);
                    return Err(ureq::Error::StatusCode(403));
                }
                Ok(200)
            },
            || now.get(),
        );
        assert_eq!(result.unwrap(), (200, Some(5002)));
        assert_eq!((resolved, requests), (2, 2));
    }

    #[test]
    fn no_retry_for_player_denials_or_nonexpired_audio_errors() {
        for deadline in ["invalid", "200"] {
            for code in [401, 403, 429, 503] {
                let mut resolved = 0;
                let mut requests = 0;
                let result = acquire(
                    &AtomicBool::new(false),
                    || {
                        resolved += 1;
                        Ok(sample(deadline))
                    },
                    |_| -> Result<(), _> {
                        requests += 1;
                        Err(ureq::Error::StatusCode(code))
                    },
                    || 100,
                );
                assert_eq!((resolved, requests), (1, 1));
                let err = result.unwrap_err();
                assert_eq!(
                    matches!(err, Failure::Service(_)),
                    matches!(code, 401 | 403)
                );
                let msg = err.message();
                assert!(!msg.contains("fixture"));
                if code == 403 {
                    assert!(msg.contains("403"));
                    assert_ne!(
                        msg,
                        request_error(ureq::Error::StatusCode(403), false).message()
                    );
                }
            }
        }
        let mut resolves = 0;
        let err = acquire(
            &AtomicBool::new(false),
            || {
                resolves += 1;
                Err(request_error(ureq::Error::StatusCode(403), false))
            },
            |_| -> Result<(), _> { panic!("player refused the request") },
            || 100,
        )
        .unwrap_err();
        assert_eq!(resolves, 1);
        assert!(matches!(err, Failure::Service(_)));
    }

    #[test]
    fn cancellation_between_metadata_and_audio_stops_retry() {
        let cancel = AtomicBool::new(false);
        let result = acquire(
            &cancel,
            || {
                cancel.store(true, Ordering::Relaxed);
                Ok(sample("100"))
            },
            |_| -> Result<(), _> { panic!("cancelled request") },
            || 100,
        );
        assert!(matches!(result, Err(Failure::Direct(_))));
    }
}
