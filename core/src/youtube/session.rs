// the youtube music account, kept apart from everything else the app saves
//
// a signed-in session is a set of browser cookies, and those cookies are as good as the
// password while they last: whoever holds them can read and change the account's music
// library. they are therefore never written into the library file, never sent to a paired
// phone, never included in an exported backup and never logged. on a desktop they live in
// the system's own keychain (secret service on linux, credential manager on windows,
// keychain on macos), which encrypts them with the user's login and only hands them back
// to the same user on the same machine. when no keychain is available they fall back to a
// file only the current user can read, and the settings page says so plainly.

use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use std::fmt;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

// the origin every signed request is signed for, and the only host the cookies are ever sent to
pub const ORIGIN: &str = "https://music.youtube.com";

const SERVICE: &str = "KuroMusic";
const ENTRY: &str = "youtube-music";
const FILE_NAME: &str = "YouTubeSession.json";

// a session the account never sees, only the browser the login ran in does
#[derive(Clone, Serialize, Deserialize)]
pub struct YtSession {
    // the full cookie header, the secret half of the session
    cookie: String,
    // which account of the browser's several it is, sent as X-Goog-AuthUser
    #[serde(default)]
    pub auth_user: u32,
    // the visitor id the login was made under, so browsing continues the same history
    #[serde(default)]
    pub visitor_data: Option<String>,
    // the channel's display name, shown in settings, and its picture
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub avatar: Option<String>,
    #[serde(default)]
    pub saved_at: u64,
    // when the first of these cookies expires, so settings can warn before it happens
    #[serde(default)]
    pub expires_at: Option<u64>,
}

// never let the cookies reach a log, a panic message or a debug print
impl fmt::Debug for YtSession {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("YtSession")
            .field("name", &self.name)
            .field("auth_user", &self.auth_user)
            .field("cookies", &"<redacted>")
            .finish()
    }
}

impl YtSession {
    pub fn new(cookie: String, auth_user: u32, visitor_data: Option<String>) -> Self {
        Self {
            cookie,
            auth_user,
            visitor_data,
            name: None,
            avatar: None,
            saved_at: now(),
            expires_at: None,
        }
    }

    // the session built from what the login window hands over
    //
    // only cookies that belong to youtube survive this. a browser that just logged into
    // google also holds the cookies for gmail, drive and the rest of the account, and
    // those are not needed to browse youtube music: dropping them here means the secret
    // this app saves can never be replayed against the listener's mail
    pub fn from_capture(
        cookies: &[CapturedCookie],
        auth_user: u32,
        visitor_data: Option<String>,
    ) -> Option<Self> {
        let now = now();
        let mut parts: Vec<String> = Vec::new();
        let mut expires_at: Option<u64> = None;
        for cookie in cookies {
            if !is_youtube_host(&cookie.domain) {
                continue;
            }
            if cookie.name.is_empty() || cookie.value.is_empty() {
                continue;
            }
            // an expired cookie in the jar is not part of the session
            if let Some(expires) = cookie.expires {
                if expires <= now {
                    continue;
                }
                expires_at = Some(expires_at.map_or(expires, |e: u64| e.min(expires)));
            }
            parts.push(format!("{}={}", cookie.name, cookie.value));
        }
        let session = Self {
            cookie: parts.join("; "),
            auth_user,
            visitor_data,
            name: None,
            avatar: None,
            saved_at: now,
            expires_at,
        };
        session.is_signed_in().then_some(session)
    }

    // true when the cookies are close enough to their own end that a reconnect is worth
    // mentioning before it surprises the listener mid-song
    pub fn expires_soon(&self) -> bool {
        self.expires_at.is_some_and(|at| at.saturating_sub(now()) < 14 * 86_400)
    }

    pub fn cookie_header(&self) -> &str {
        &self.cookie
    }

    // the cookie that signs the request, modern logins carry it under the 3p name
    fn sapisid(&self) -> Option<&str> {
        cookie_value(&self.cookie, "SAPISID").or_else(|| cookie_value(&self.cookie, "__Secure-3PAPISID"))
    }

    // what makes youtube trust a request from here: the timestamp, the secret cookie and
    // the origin run together and hashed, so the cookie itself never travels in a header
    pub fn authorization(&self, origin: &str) -> Option<String> {
        let sid = self.sapisid()?;
        let ts = now();
        let mut hasher = Sha1::new();
        hasher.update(format!("{ts} {sid} {origin}").as_bytes());
        let hex: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
        Some(format!("SAPISIDHASH {ts}_{hex}"))
    }

    pub fn is_signed_in(&self) -> bool {
        self.sapisid().is_some()
    }

    pub fn load() -> Option<Self> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if let Some(raw) = keychain_get() {
            if let Ok(session) = serde_json::from_str::<YtSession>(&raw) {
                if session.is_signed_in() {
                    kept_in(Storage::Keychain);
                    return Some(session);
                }
            }
        }
        let raw = std::fs::read_to_string(session_path()).ok()?;
        let session: YtSession = serde_json::from_str(&raw).ok()?;
        if session.is_signed_in() {
            kept_in(Storage::PrivateFile);
            return Some(session);
        }
        None
    }

    pub fn save(&self) -> Result<(), String> {
        let raw = serde_json::to_string(self).map_err(|e| e.to_string())?;
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if keychain_set(&raw).is_ok() {
            // a keychain copy makes the plain file redundant, and leaving it behind would
            // keep a weaker second copy of the same secret on disk
            let _ = std::fs::remove_file(session_path());
            kept_in(Storage::Keychain);
            return Ok(());
        }
        write_private(&session_path(), raw.as_bytes())?;
        kept_in(Storage::PrivateFile);
        Ok(())
    }

    pub fn clear(&self) {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        keychain_delete();
        let _ = std::fs::remove_file(session_path());
        // nothing is stored any more, so the next answer says what the system would use
        KEPT_IN.store(0, std::sync::atomic::Ordering::Relaxed);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Storage {
    // encrypted by the operating system and unlocked with the user's login
    Keychain,
    // a file that only the current user can read, no encryption
    PrivateFile,
}

// where the secret actually ended up, which is not always where it was meant to go: a
// keychain can be present and still refuse the write, and the settings page has to say which
// one is true rather than what was attempted
static KEPT_IN: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

fn kept_in(storage: Storage) {
    KEPT_IN.store(
        if storage == Storage::Keychain { 1 } else { 2 },
        std::sync::atomic::Ordering::Relaxed,
    );
}

// before anything was saved this asks the system what it would use, and after a save it
// answers what was really used
pub fn kept() -> Storage {
    match KEPT_IN.load(std::sync::atomic::Ordering::Relaxed) {
        1 => Storage::Keychain,
        2 => Storage::PrivateFile,
        _ => storage_kind(),
    }
}

// a cookie exactly as the login window handed it over, without any of the session's own
// fields, so the filtering happens in one place the tests can reach
pub struct CapturedCookie {
    pub name: String,
    pub value: String,
    pub domain: String,
    pub expires: Option<u64>,
}

// youtube's own hosts only, never google.com: the login page sets both, and the music api
// needs only these
fn is_youtube_host(domain: &str) -> bool {
    let domain = domain.trim().trim_start_matches('.').to_ascii_lowercase();
    domain == "youtube.com" || domain.ends_with(".youtube.com")
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn cookie_value<'a>(cookie: &'a str, name: &str) -> Option<&'a str> {
    cookie.split(';').find_map(|part| {
        let (k, v) = part.split_once('=')?;
        (k.trim() == name).then(|| v.trim())
    })
}

fn session_path() -> PathBuf {
    crate::profiles::active_data_dir().join(FILE_NAME)
}

// a file nobody else on the machine can read, and a rename so an interrupted save never
// leaves half a session behind
fn write_private(path: &PathBuf, bytes: &[u8]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes).map_err(|e| format!("Couldn't save the session ({e})."))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
    }
    std::fs::rename(&tmp, path).map_err(|e| format!("Couldn't save the session ({e})."))
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn storage_kind() -> Storage {
    match keyring::Entry::new(SERVICE, ENTRY) {
        Ok(_) => Storage::Keychain,
        Err(_) => Storage::PrivateFile,
    }
}

#[cfg(any(target_os = "android", target_os = "ios"))]
fn storage_kind() -> Storage {
    Storage::PrivateFile
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn keychain_get() -> Option<String> {
    keyring::Entry::new(SERVICE, ENTRY).ok()?.get_password().ok()
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn keychain_set(raw: &str) -> keyring::Result<()> {
    keyring::Entry::new(SERVICE, ENTRY)?.set_password(raw)
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn keychain_delete() {
    if let Ok(entry) = keyring::Entry::new(SERVICE, ENTRY) {
        let _ = entry.delete_credential();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_only_with_the_secret_cookie() {
        let s = YtSession::new("SID=abc; SAPISID=secret123; HSID=x".into(), 0, None);
        let auth = s.authorization(ORIGIN).unwrap();
        assert!(auth.starts_with("SAPISIDHASH "));
        assert!(!auth.contains("secret123"));
        assert!(s.is_signed_in());
    }

    #[test]
    fn a_cookie_without_the_secret_is_not_signed_in() {
        let s = YtSession::new("SID=abc; HSID=x".into(), 0, None);
        assert!(!s.is_signed_in());
        assert!(s.authorization(ORIGIN).is_none());
    }

    #[test]
    fn debug_never_prints_the_cookies() {
        let s = YtSession::new("SAPISID=secret123".into(), 0, None);
        let printed = format!("{s:?}");
        assert!(!printed.contains("secret123"));
        assert!(printed.contains("<redacted>"));
    }

    #[test]
    fn reads_the_3p_cookie_name() {
        let s = YtSession::new("__Secure-3PAPISID=long-secret".into(), 1, None);
        assert!(s.is_signed_in());
        assert_eq!(s.auth_user, 1);
    }

    #[test]
    fn capture_keeps_youtube_cookies_and_drops_google_ones() {
        let cookies = vec![
            CapturedCookie { name: "SAPISID".into(), value: "yt-secret".into(), domain: ".youtube.com".into(), expires: None },
            CapturedCookie { name: "SID".into(), value: "mail-secret".into(), domain: ".google.com".into(), expires: None },
            CapturedCookie { name: "HSID".into(), value: "accounts-secret".into(), domain: "accounts.google.com".into(), expires: None },
            CapturedCookie { name: "PREF".into(), value: "hl=es".into(), domain: "music.youtube.com".into(), expires: None },
        ];
        let session = YtSession::from_capture(&cookies, 0, None).expect("signed in");
        assert!(session.cookie_header().contains("SAPISID=yt-secret"));
        assert!(session.cookie_header().contains("PREF=hl=es"));
        // the mail and account cookies are not part of what this app stores
        assert!(!session.cookie_header().contains("mail-secret"));
        assert!(!session.cookie_header().contains("accounts-secret"));
    }

    #[test]
    fn capture_refuses_a_jar_without_the_secret() {
        let cookies = vec![CapturedCookie {
            name: "PREF".into(),
            value: "hl=es".into(),
            domain: ".youtube.com".into(),
            expires: None,
        }];
        assert!(YtSession::from_capture(&cookies, 0, None).is_none());
    }

    #[test]
    fn capture_skips_expired_cookies() {
        let cookies = vec![
            CapturedCookie { name: "SAPISID".into(), value: "yt-secret".into(), domain: ".youtube.com".into(), expires: Some(1_000) },
            CapturedCookie { name: "YSC".into(), value: "old".into(), domain: ".youtube.com".into(), expires: Some(1_000) },
        ];
        // the only real cookie expired in 1970, so there is nothing to keep
        assert!(YtSession::from_capture(&cookies, 0, None).is_none());
    }
}
