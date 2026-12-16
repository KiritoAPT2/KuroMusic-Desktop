// signing in to the listener's own youtube music account
//
// the sign-in window is a separate binary (login/) on purpose: it links a whole web engine,
// and the player should neither carry that weight nor risk a crash inside its render loop.
// while it is open every cookie lives in that process's memory only, and when it succeeds
// it hands the youtube cookies back as one json line on stdout. nothing this produces is
// ever written to a file, a log or a command line argument.
//
// the app only ever keeps the resulting session in the operating system's keychain (see
// session.rs), so a stolen disk holds nothing readable and a copied library carries nothing.

#[cfg(any(target_os = "linux", target_os = "windows", test))]
use crate::youtube::session::CapturedCookie;
use crate::youtube::session::YtSession;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use std::path::PathBuf;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use std::process::Stdio;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use std::time::Duration;

// the window gives up by itself after ten minutes, so waiting a little longer than that is
// enough to learn it failed without ever hanging the settings page
#[cfg(any(target_os = "linux", target_os = "windows"))]
const WAIT_LIMIT: Duration = Duration::from_secs(11 * 60);

#[derive(Clone)]
pub enum LoginError {
    // the listener closed the window, which is not a failure worth a message
    Cancelled,
    TimedOut,
    // the helper binary isn't where it should be, or the display refused it
    Unavailable(String),
    Failed(String),
}

impl LoginError {
    pub fn message(&self) -> String {
        match self {
            LoginError::Cancelled => "Signing in was cancelled.".to_string(),
            LoginError::TimedOut => "The sign-in window gave up after ten minutes.".to_string(),
            LoginError::Unavailable(why) | LoginError::Failed(why) => why.clone(),
        }
    }
}

// whether the account's cookies are in the keychain or, worse, in a file only the current
// user can read: the settings page shows which one, because the difference matters
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Where {
    Keychain,
    PrivateFile,
}

impl Where {
    pub fn is_keychain(self) -> bool {
        self == Where::Keychain
    }
}

// everything settings needs to draw the account row without touching the secret
#[derive(Clone)]
pub struct AccountStatus {
    pub signed_in: bool,
    // the account is still remembered but youtube stopped accepting it
    pub expired: bool,
    pub name: Option<String>,
    pub avatar: Option<String>,
    // the cookies expire on their own in a couple of years; warn before it happens
    pub expires_soon: bool,
    pub where_: Where,
}

impl AccountStatus {
    pub fn signed_out(where_: Where) -> Self {
        Self {
            signed_in: false,
            expired: false,
            name: None,
            avatar: None,
            expires_soon: false,
            where_,
        }
    }
}

// opens the sign-in window and waits for the cookies it comes back with
//
// linux speaks gtk and webkit, windows speaks webview2; macos still needs wkwebview
// before it can join them, and until then the row says so plainly instead of failing oddly
#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub async fn sign_in() -> Result<YtSession, LoginError> {
    Err(LoginError::Unavailable(
        "Signing in to YouTube Music isn't available on this platform yet.".to_string(),
    ))
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub async fn sign_in() -> Result<YtSession, LoginError> {
    let path = helper().ok_or_else(|| {
        LoginError::Unavailable("The sign-in window isn't installed next to the app.".to_string())
    })?;
    let mut cmd = tokio::process::Command::new(&path);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        // closing the app, or the window never answering, must not leave that process behind
        .kill_on_drop(true);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    let child = cmd
        .spawn()
        .map_err(|error| LoginError::Unavailable(format!("Couldn't open the sign-in window ({error}).")))?;

    let output = match tokio::time::timeout(WAIT_LIMIT, child.wait_with_output()).await {
        Ok(Ok(output)) => output,
        Ok(Err(error)) => return Err(LoginError::Failed(format!("The sign-in window failed ({error})."))),
        Err(_) => return Err(LoginError::TimedOut),
    };

    match output.status.code() {
        Some(0) => session_from_stdout(&output.stdout)
            .ok_or_else(|| LoginError::Failed("The sign-in window came back without a usable session.".to_string())),
        Some(2) => Err(LoginError::Cancelled),
        Some(3) => Err(LoginError::TimedOut),
        Some(code) => Err(LoginError::Failed(format!("The sign-in window stopped with code {code}."))),
        None => Err(LoginError::Failed("The sign-in window was closed before it finished.".to_string())),
    }
}

// the helper normally sits beside the app, and in the crate's own target folder while
// someone is running the player from a checkout; an env var covers anything unusual
#[cfg(any(target_os = "linux", target_os = "windows"))]
fn helper() -> Option<PathBuf> {
    let name = if cfg!(windows) { "kuromusic-login.exe" } else { "kuromusic-login" };
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(configured) = std::env::var_os("KUROMUSIC_LOGIN") {
        candidates.push(PathBuf::from(configured));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join(name));
            // a checkout builds the app in native/target/<profile> and the sign-in window in
            // login/target/<profile>, so walk up looking for that layout
            let mut up = Some(dir);
            for _ in 0..5 {
                let Some(current) = up else { break };
                for profile in ["release", "debug"] {
                    candidates.push(current.join("login").join("target").join(profile).join(name));
                }
                up = current.parent();
            }
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        candidates.push(PathBuf::from(home).join(".local/bin").join(name));
    }
    candidates.into_iter().find(|path| path.is_file())
}

// one json line, nothing else, and only the youtube cookies survive the parse
#[cfg(any(target_os = "linux", target_os = "windows", test))]
fn session_from_stdout(stdout: &[u8]) -> Option<YtSession> {
    let text = String::from_utf8_lossy(stdout);
    let line = text.lines().find(|line| line.trim_start().starts_with('{'))?;
    let parsed: serde_json::Value = serde_json::from_str(line.trim()).ok()?;
    let cookies: Vec<CapturedCookie> = parsed
        .get("cookies")?
        .as_array()?
        .iter()
        .filter_map(|cookie| {
            Some(CapturedCookie {
                name: cookie.get("name")?.as_str()?.to_string(),
                value: cookie.get("value")?.as_str()?.to_string(),
                domain: cookie.get("domain")?.as_str()?.to_string(),
                expires: cookie.get("expires").and_then(|at| at.as_u64()),
            })
        })
        .collect();
    let auth_user = parsed
        .get("auth_user")
        .and_then(|value| value.as_u64())
        .unwrap_or(0) as u32;
    let visitor_data = parsed
        .get("visitor_data")
        .and_then(|value| value.as_str())
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    YtSession::from_capture(&cookies, auth_user, visitor_data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_the_line_the_window_prints() {
        let line = json!({
            "cookies": [
                { "name": "SAPISID", "value": "secret", "domain": ".youtube.com", "expires": null },
                { "name": "PREF", "value": "hl=es", "domain": ".youtube.com", "expires": null }
            ],
            "auth_user": 0,
            "visitor_data": "visitor-1"
        })
        .to_string();
        let session = session_from_stdout(line.as_bytes()).expect("a session");
        assert!(session.is_signed_in());
        assert_eq!(session.visitor_data.as_deref(), Some("visitor-1"));
    }

    // a stand-in for the real window: same contract, prints one json line and exits
    #[cfg(target_os = "linux")]
    fn fake_helper(name: &str, script: &str) -> std::path::PathBuf {
        use std::io::Write;
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("kuro-login-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("kuromusic-login");
        let mut file = std::fs::File::create(&path).unwrap();
        writeln!(file, "#!/bin/sh").unwrap();
        writeln!(file, "{script}").unwrap();
        drop(file);
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
        path
    }

    // the fake windows share one environment variable, so both runs live in one test
    #[cfg(target_os = "linux")]
    #[test]
    fn talks_to_the_window_and_reads_its_answer() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();

        let path = fake_helper(
            "ok",
            "printf '%s\\n' '{\"cookies\":[{\"name\":\"SAPISID\",\"value\":\"secret\",\"domain\":\".youtube.com\",\"expires\":null}],\"auth_user\":0,\"visitor_data\":\"v1\"}'",
        );
        std::env::set_var("KUROMUSIC_LOGIN", &path);
        let session = runtime.block_on(sign_in()).ok().expect("a session");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
        assert!(session.is_signed_in());
        assert_eq!(session.visitor_data.as_deref(), Some("v1"));

        // closing the window on purpose is a cancel the page can show as such
        let path = fake_helper("cancel", "exit 2");
        std::env::set_var("KUROMUSIC_LOGIN", &path);
        let error = runtime.block_on(sign_in()).err().expect("not a session");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
        assert!(matches!(error, LoginError::Cancelled));

        // a window that dies on its own is a failure, not a cancel
        let path = fake_helper("broken", "exit 1");
        std::env::set_var("KUROMUSIC_LOGIN", &path);
        let error = runtime.block_on(sign_in()).err().expect("not a session");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
        std::env::remove_var("KUROMUSIC_LOGIN");
        assert!(matches!(error, LoginError::Failed(_)));
    }

    #[test]
    fn ignores_anything_a_captured_page_could_have_written() {
        assert!(session_from_stdout(b"kuromusic-login: hello\n").is_none());
        assert!(session_from_stdout(b"{\"cookies\": []}").is_none());
    }
}
