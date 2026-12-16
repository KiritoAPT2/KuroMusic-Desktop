#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

// KuroMusic's sign-in window.
//
// It opens the real Google page in an ephemeral webview (no profile, no cache, no cookie
// jar on disk), waits until the jar holds a youtube secret, writes the youtube cookies to
// stdout as one json line and quits.
//
// The app runs this as a separate process only while someone connects their account, so
// nothing here costs the music player anything: when the window closes the whole process
// is gone and every byte this page touched is released.
//
// stdout carries exactly one json line and nothing else; every message goes to stderr.
// The cookies never pass through a file, a command line argument or a log.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

// the account page, asking google to come back to music.youtube.com once it is done
pub(crate) const LOGIN_URL: &str =
    "https://accounts.google.com/ServiceLogin?service=youtube&continue=https%3A%2F%2Fmusic.youtube.com%2F";

pub(crate) const MUSIC_ORIGIN: &str = "https://music.youtube.com";

// how long the window may stay open before it gives up on its own
pub(crate) const TIMEOUT_SECS: u32 = 10 * 60;

// the two numbers the music api wants: which account of the jar is this one, and the
// visitor id the page was served with. both live in ytcfg, which only exists once the
// real page has run, so they are read from the page itself instead of guessed
pub(crate) const STATE_SCRIPT: &str = r#"(function () {
  try {
    var cfg = window.ytcfg;
    if (!cfg || !cfg.get) { return '{}'; }
    return JSON.stringify({
      auth_user: String(cfg.get('SESSION_INDEX') || '0'),
      visitor_data: cfg.get('VISITOR_DATA') || ''
    });
  } catch (e) { return '{}'; }
})()"#;

pub(crate) const EXIT_OK: i32 = 0;
pub(crate) const EXIT_FAILED: i32 = 1;
pub(crate) const EXIT_CANCELLED: i32 = 2;
pub(crate) const EXIT_TIMEOUT: i32 = 3;

pub(crate) fn parse_state_json(raw: &str) -> (u32, Option<String>) {
    let Ok(parsed) = serde_json::from_str::<serde_json::Value>(raw) else {
        return (0, None);
    };
    let auth_user = parsed
        .get("auth_user")
        .and_then(|value| value.as_str())
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(0);
    let visitor_data = parsed
        .get("visitor_data")
        .and_then(|value| value.as_str())
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    (auth_user, visitor_data)
}

pub(crate) fn print_session_json(
    cookies: Vec<serde_json::Value>,
    auth_user: u32,
    visitor_data: Option<String>,
) {
    let payload = serde_json::json!({
        "cookies": cookies,
        "auth_user": auth_user,
        "visitor_data": visitor_data,
    });
    println!("{payload}");
    use std::io::Write;
    let _ = std::io::stdout().flush();
}

fn main() {
    #[cfg(target_os = "linux")]
    let code = linux::run();
    #[cfg(target_os = "windows")]
    let code = windows::run();
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    let code = {
        eprintln!("kuromusic-login: unsupported platform");
        EXIT_FAILED
    };

    std::process::exit(code);
}
