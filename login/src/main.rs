// KuroMusic's sign-in window.
//
// It opens the real Google page in a webview that keeps everything in memory (WebKit's
// ephemeral context: no profile, no cache, no cookie jar on disk), waits until the jar
// holds a youtube secret, writes the youtube cookies to stdout as json and quits.
//
// The app runs this as a separate process only while someone connects their account, so
// nothing here costs the music player anything: when the window closes the whole process
// is gone and every byte this page touched is released.
//
// stdout carries exactly one json line and nothing else; every message goes to stderr.
// The cookies never pass through a file, a command line argument or a log.

use gtk::prelude::*;
use gtk::{gdk, glib};
use javascriptcore::ValueExt;
use std::cell::Cell;
use std::rc::Rc;
use webkit2gtk::{CookieManagerExt, SettingsExt, WebViewExt, WebsiteDataManagerExt};

// the account page, asking google to come back to music.youtube.com once it is done
const LOGIN_URL: &str =
    "https://accounts.google.com/ServiceLogin?service=youtube&continue=https%3A%2F%2Fmusic.youtube.com%2F";

const MUSIC_ORIGIN: &str = "https://music.youtube.com";

// a plain browser user agent, because google answers webkit's own name with a page that
// refuses to sign in
const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64; rv:140.0) Gecko/20100101 Firefox/140.0";

// how long the window may stay open before it gives up on its own
const TIMEOUT_SECS: u32 = 10 * 60;

// the two numbers the music api wants: which account of the jar is this one, and the
// visitor id the page was served with. both live in ytcfg, which only exists once the
// real page has run, so they are read from the page itself instead of guessed
const STATE_SCRIPT: &str = r#"(function () {
  try {
    var cfg = window.ytcfg;
    if (!cfg || !cfg.get) { return '{}'; }
    return JSON.stringify({
      auth_user: String(cfg.get('SESSION_INDEX') || '0'),
      visitor_data: cfg.get('VISITOR_DATA') || ''
    });
  } catch (e) { return '{}'; }
})()"#;

const EXIT_OK: i32 = 0;
const EXIT_FAILED: i32 = 1;
const EXIT_CANCELLED: i32 = 2;
const EXIT_TIMEOUT: i32 = 3;

fn main() {
    if gtk::init().is_err() {
        eprintln!("kuromusic-login: no display available");
        std::process::exit(EXIT_FAILED);
    }

    let code = Rc::new(Cell::new(EXIT_CANCELLED));

    // ephemeral: webkit keeps cookies, cache and storage in memory for this run and throws
    // them away when the process ends, so no profile and no jar ever reach the disk
    let context = webkit2gtk::WebContext::new_ephemeral();
    let view = webkit2gtk::WebView::builder().web_context(&context).build();

    if let Some(settings) = webkit2gtk::WebViewExt::settings(&view) {
        settings.set_user_agent(Some(USER_AGENT));
        settings.set_enable_developer_extras(false);
    }
    view.set_background_color(&gdk::RGBA::new(0.0, 0.0, 0.0, 1.0));

    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("KuroMusic · YouTube Music");
    window.set_default_size(1000, 780);
    window.add(&view);

    // closing the window is a cancel, not an error
    {
        let code = code.clone();
        window.connect_delete_event(move |_, _| {
            code.set(EXIT_CANCELLED);
            gtk::main_quit();
            glib::Propagation::Proceed
        });
    }

    // a page that refuses to load leaves a blank window, and stderr saying why is the only
    // way to find out afterwards; the parent app ignores stderr entirely
    view.connect_load_failed(|_, _event, uri, error| {
        eprintln!("kuromusic-login: {uri} didn't load ({error})");
        false
    });

    // a signed-in landing is captured, and while the listener is still on the login page
    // the window simply waits for the next page to finish
    let busy = Rc::new(Cell::new(false));
    {
        let view_ref = view.clone();
        let code = code.clone();
        let busy = busy.clone();
        view.connect_load_changed(move |_, event| {
            if event != webkit2gtk::LoadEvent::Finished {
                return;
            }
            let uri = view_ref.uri().unwrap_or_default().to_string();
            if !uri.starts_with(MUSIC_ORIGIN) || busy.get() {
                return;
            }
            busy.set(true);
            let view_ref = view_ref.clone();
            let code = code.clone();
            let busy = busy.clone();
            // the page reports finished a moment before the last cookies are written, and
            // asking too early finds a jar that still looks like a guest's
            glib::timeout_add_local_once(std::time::Duration::from_millis(900), move || {
                busy.set(false);
                capture(&view_ref, &code);
            });
        });
    }

    {
        let code = code.clone();
        glib::timeout_add_seconds_local_once(TIMEOUT_SECS, move || {
            code.set(EXIT_TIMEOUT);
            gtk::main_quit();
        });
    }

    window.show_all();
    view.load_uri(LOGIN_URL);
    gtk::main();

    std::process::exit(code.get());
}

// reads ytcfg from the page and, once it has the account numbers, asks webkit's cookie
// manager for what music.youtube.com holds and finishes the run when the jar carries a
// secret youtube will sign requests with
fn capture(view: &webkit2gtk::WebView, code: &Rc<Cell<i32>>) {
    let page = view.clone();
    let target = view.clone();
    let code = code.clone();
    page.evaluate_javascript(
        STATE_SCRIPT,
        None,
        None,
        None::<&gtk::gio::Cancellable>,
        move |result| {
            let (auth_user, visitor_data) = read_state(&result);
            let Some(manager) = target
                .website_data_manager()
                .and_then(|data| data.cookie_manager())
            else {
                eprintln!("kuromusic-login: the webview has no cookie manager");
                return;
            };
            let code = code.clone();
            manager.cookies(
                MUSIC_ORIGIN,
                None::<&gtk::gio::Cancellable>,
                move |result| {
                    let mut cookies = match result {
                        Ok(cookies) => cookies,
                        Err(error) => {
                            eprintln!("kuromusic-login: couldn't read the cookies ({error})");
                            return;
                        }
                    };
                    let mut captured: Vec<serde_json::Value> = Vec::new();
                    let mut signed_in = false;
                    for cookie in cookies.iter_mut() {
                        let Some(name) = cookie.name().map(|name| name.to_string()) else {
                            continue;
                        };
                        let Some(value) = cookie.value().map(|value| value.to_string()) else {
                            continue;
                        };
                        if value.is_empty() {
                            continue;
                        }
                        // the jar has to show one of the secrets google signs a signed-in
                        // request with
                        if matches!(
                            name.as_str(),
                            "SAPISID" | "__Secure-3PAPISID" | "__Secure-1PAPISID"
                        ) {
                            signed_in = true;
                        }
                        // a host-only cookie carries no domain, and everything this window
                        // keeps belongs to the music page it was asked about
                        let domain = cookie
                            .domain()
                            .map(|domain| domain.to_string())
                            .filter(|domain| !domain.is_empty())
                            .unwrap_or_else(|| "music.youtube.com".to_string());
                        captured.push(serde_json::json!({
                            "name": name,
                            "value": value,
                            "domain": domain,
                            "expires": cookie.expires().map(|at| at.to_unix()),
                        }));
                    }
                    if !signed_in {
                        // still a guest, so keep the window open and try again on the next
                        // page the listener reaches
                        return;
                    }

                    let payload = serde_json::json!({
                        "cookies": captured,
                        "auth_user": auth_user,
                        "visitor_data": visitor_data,
                    });
                    println!("{payload}");
                    use std::io::Write;
                    let _ = std::io::stdout().flush();
                    code.set(EXIT_OK);
                    gtk::main_quit();
                },
            );
        },
    );
}

// the page hands back one json string; anything unexpected means "no numbers", which the
// session treats the same way it treats a missing visitor id
fn read_state(result: &Result<javascriptcore::Value, glib::Error>) -> (u32, Option<String>) {
    let Ok(value) = result else {
        return (0, None);
    };
    let raw = value.to_str().to_string();
    let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&raw) else {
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
