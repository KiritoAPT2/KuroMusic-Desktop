// Linux sign-in window using GTK + WebKit2GTK.

use gtk::prelude::*;
use gtk::{gdk, glib};
use javascriptcore::ValueExt;
use std::cell::Cell;
use std::rc::Rc;
use webkit2gtk::{CookieManagerExt, SettingsExt, WebViewExt, WebsiteDataManagerExt};

use crate::{
    parse_state_json, print_session_json, EXIT_CANCELLED, EXIT_FAILED, EXIT_OK, EXIT_TIMEOUT,
    LOGIN_URL, MUSIC_ORIGIN, STATE_SCRIPT, TIMEOUT_SECS,
};

// a plain browser user agent, because google answers webkit's own name with a page that
// refuses to sign in
const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64; rv:140.0) Gecko/20100101 Firefox/140.0";

pub fn run() -> i32 {
    if gtk::init().is_err() {
        eprintln!("kuromusic-login: no display available");
        return EXIT_FAILED;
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

    code.get()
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
                        if matches!(
                            name.as_str(),
                            "SAPISID" | "__Secure-3PAPISID" | "__Secure-1PAPISID"
                        ) {
                            signed_in = true;
                        }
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
                        return;
                    }

                    print_session_json(captured, auth_user, visitor_data);
                    code.set(EXIT_OK);
                    gtk::main_quit();
                },
            );
        },
    );
}

fn read_state(result: &Result<javascriptcore::Value, glib::Error>) -> (u32, Option<String>) {
    let Ok(value) = result else {
        return (0, None);
    };
    parse_state_json(&value.to_str())
}
