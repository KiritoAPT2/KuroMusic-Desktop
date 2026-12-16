// Windows sign-in window using Edge WebView2 (via webview2-com + Win32).

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2, ICoreWebView2Controller,
    ICoreWebView2Cookie, ICoreWebView2Environment, ICoreWebView2Environment10,
    ICoreWebView2NavigationCompletedEventArgs,
};
use webview2_com::{
    take_pwstr, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler, ExecuteScriptCompletedHandler,
    GetCookiesCompletedHandler, NavigationCompletedEventHandler,
};
use windows::core::{w, Interface, BOOL, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetStockObject, BLACK_BRUSH, HBRUSH};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetMessageW, KillTimer,
    LoadCursorW, PostMessageW, PostQuitMessage, RegisterClassExW, SetTimer, ShowWindow,
    TranslateMessage, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, IDC_ARROW, MSG, SW_SHOW, WM_APP,
    WM_CLOSE, WM_DESTROY, WM_SIZE, WM_TIMER, WNDCLASSEXW, WS_OVERLAPPEDWINDOW,
};

use crate::{
    parse_state_json, print_session_json, EXIT_CANCELLED, EXIT_FAILED, EXIT_OK, EXIT_TIMEOUT,
    LOGIN_URL, MUSIC_ORIGIN, STATE_SCRIPT, TIMEOUT_SECS,
};

const TIMER_CAPTURE_ID: usize = 1;
const TIMER_TIMEOUT_ID: usize = 2;
const WM_CAPTURE_NOW: u32 = WM_APP + 1;

struct AppState {
    hwnd: HWND,
    controller: Option<ICoreWebView2Controller>,
    webview: Option<ICoreWebView2>,
    busy: bool,
    exit_code: i32,
}

thread_local! {
    static STATE: RefCell<Option<Rc<RefCell<AppState>>>> = const { RefCell::new(None) };
}

pub fn run() -> i32 {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }

    let temp_dir = std::env::temp_dir().join(format!("kuromusic-login-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp_dir);

    let hwnd = match create_main_window() {
        Ok(hwnd) => hwnd,
        Err(error) => {
            eprintln!("kuromusic-login: couldn't create window ({error})");
            unsafe { CoUninitialize() };
            return EXIT_FAILED;
        }
    };

    let state = Rc::new(RefCell::new(AppState {
        hwnd,
        controller: None,
        webview: None,
        busy: false,
        exit_code: EXIT_CANCELLED,
    }));

    STATE.with(|slot| {
        *slot.borrow_mut() = Some(Rc::clone(&state));
    });

    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        SetTimer(Some(hwnd), TIMER_TIMEOUT_ID, TIMEOUT_SECS * 1000, None);
    }

    if let Err(error) = init_webview(hwnd, &temp_dir, Rc::clone(&state)) {
        eprintln!("kuromusic-login: couldn't initialize WebView2 ({error})");
        let _ = std::fs::remove_dir_all(&temp_dir);
        unsafe { CoUninitialize() };
        return EXIT_FAILED;
    }

    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    let exit_code = state.borrow().exit_code;
    // Drop WebView2 COM objects before removing the temp user data directory.
    {
        let mut s = state.borrow_mut();
        s.webview = None;
        if let Some(controller) = s.controller.take() {
            unsafe {
                let _ = controller.Close();
            }
        }
    }
    STATE.with(|slot| {
        *slot.borrow_mut() = None;
    });
    let _ = std::fs::remove_dir_all(&temp_dir);
    unsafe { CoUninitialize() };

    exit_code
}

fn create_main_window() -> windows::core::Result<HWND> {
    unsafe {
        let hinstance = GetModuleHandleW(None)?;
        let class_name = w!("KuroMusicLoginWindow");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance.into(),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
            lpszClassName: class_name,
            ..Default::default()
        };
        RegisterClassExW(&wc);

        CreateWindowExW(
            Default::default(),
            class_name,
            w!("KuroMusic · YouTube Music"),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1000,
            780,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
    }
}

fn init_webview(
    hwnd: HWND,
    temp_dir: &PathBuf,
    state: Rc<RefCell<AppState>>,
) -> windows::core::Result<()> {
    let user_data = HSTRING::from(temp_dir.to_string_lossy().as_ref());
    let env_handler = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
        move |result, env: Option<ICoreWebView2Environment>| {
            result?;
            let Some(env) = env else {
                return Ok(());
            };
            let state_ctrl = Rc::clone(&state);
            let ctrl_handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
                move |result, controller: Option<ICoreWebView2Controller>| {
                    result?;
                    let Some(controller) = controller else {
                        return Ok(());
                    };
                    on_controller_created(hwnd, controller, state_ctrl);
                    Ok(())
                },
            ));

            unsafe {
                if let Ok(env10) = env.cast::<ICoreWebView2Environment10>() {
                    if let Ok(opts) = env10.CreateCoreWebView2ControllerOptions() {
                        let _ = opts.SetIsInPrivateModeEnabled(true);
                        return env10.CreateCoreWebView2ControllerWithOptions(
                            hwnd,
                            &opts,
                            &ctrl_handler,
                        );
                    }
                }
                env.CreateCoreWebView2Controller(hwnd, &ctrl_handler)
            }
        },
    ));

    unsafe {
        CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            &user_data,
            None,
            &env_handler,
        )
    }
}

fn on_controller_created(
    hwnd: HWND,
    controller: ICoreWebView2Controller,
    state: Rc<RefCell<AppState>>,
) {
    unsafe {
        let mut rect = RECT::default();
        let _ = GetClientRect(hwnd, &mut rect);
        let _ = controller.SetBounds(rect);
        let _ = controller.SetIsVisible(true);
    }

    let Ok(webview) = (unsafe { controller.CoreWebView2() }) else {
        eprintln!("kuromusic-login: couldn't get CoreWebView2");
        state.borrow_mut().exit_code = EXIT_FAILED;
        unsafe { PostQuitMessage(0) };
        return;
    };

    if let Ok(settings) = unsafe { webview.Settings() } {
        unsafe {
            let _ = settings.SetAreDevToolsEnabled(false);
        }
    }

    let nav_state = Rc::clone(&state);
    let mut token = Default::default();
    let nav_handler = NavigationCompletedEventHandler::create(Box::new(
        move |sender: Option<ICoreWebView2>,
              args: Option<ICoreWebView2NavigationCompletedEventArgs>| {
            let Some(webview) = sender else {
                return Ok(());
            };
            if let Some(args) = args {
                let mut success = BOOL(0);
                if unsafe { args.IsSuccess(&mut success) }.is_ok() && !success.as_bool() {
                    return Ok(());
                }
            }
            let mut uri_ptr = windows::core::PWSTR::null();
            if unsafe { webview.Source(&mut uri_ptr) }.is_err() {
                return Ok(());
            }
            let uri = take_pwstr(uri_ptr);
            if !uri.starts_with(MUSIC_ORIGIN) {
                return Ok(());
            }
            let mut s = nav_state.borrow_mut();
            if s.busy {
                return Ok(());
            }
            s.busy = true;
            let target_hwnd = s.hwnd;
            drop(s);
            unsafe {
                SetTimer(Some(target_hwnd), TIMER_CAPTURE_ID, 900, None);
            }
            Ok(())
        },
    ));
    unsafe {
        let _ = webview.add_NavigationCompleted(&nav_handler, &mut token);
    }

    {
        let mut s = state.borrow_mut();
        s.controller = Some(controller);
        s.webview = Some(webview.clone());
    }

    let login_url = HSTRING::from(LOGIN_URL);
    if let Err(error) = unsafe { webview.Navigate(&login_url) } {
        eprintln!("kuromusic-login: Navigate failed ({error})");
        state.borrow_mut().exit_code = EXIT_FAILED;
        unsafe { PostQuitMessage(0) };
    }
}

fn capture(state: Rc<RefCell<AppState>>) {
    let Some(webview) = state.borrow().webview.clone() else {
        return;
    };

    let script = HSTRING::from(STATE_SCRIPT);
    let script_state = Rc::clone(&state);
    let script_webview = webview.clone();
    let script_handler = ExecuteScriptCompletedHandler::create(Box::new(
        move |error_code, result_json| {
            let raw = if error_code.is_ok() {
                serde_json::from_str::<String>(&result_json).unwrap_or(result_json)
            } else {
                String::new()
            };
            let (auth_user, visitor_data) = parse_state_json(&raw);

            let Ok(webview2) = script_webview.cast::<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_2>() else {
                eprintln!("kuromusic-login: ICoreWebView2_2 unavailable");
                script_state.borrow_mut().busy = false;
                return Ok(());
            };
            let Ok(cookie_manager) = (unsafe { webview2.CookieManager() }) else {
                eprintln!("kuromusic-login: CookieManager unavailable");
                script_state.borrow_mut().busy = false;
                return Ok(());
            };

            let cookies_state = Rc::clone(&script_state);
            let cookies_handler = GetCookiesCompletedHandler::create(Box::new(
                move |result, list| {
                    if result.is_err() {
                        cookies_state.borrow_mut().busy = false;
                        return Ok(());
                    }
                    let Some(list) = list else {
                        cookies_state.borrow_mut().busy = false;
                        return Ok(());
                    };
                    let mut count = 0u32;
                    if unsafe { list.Count(&mut count) }.is_err() {
                        cookies_state.borrow_mut().busy = false;
                        return Ok(());
                    }

                    let mut captured: Vec<serde_json::Value> = Vec::new();
                    let mut signed_in = false;
                    for i in 0..count {
                        let Ok(cookie): windows::core::Result<ICoreWebView2Cookie> =
                            (unsafe { list.GetValueAtIndex(i) })
                        else {
                            continue;
                        };
                        let mut name_ptr = windows::core::PWSTR::null();
                        let mut val_ptr = windows::core::PWSTR::null();
                        let mut domain_ptr = windows::core::PWSTR::null();
                        if unsafe { cookie.Name(&mut name_ptr) }.is_err()
                            || unsafe { cookie.Value(&mut val_ptr) }.is_err()
                        {
                            continue;
                        }
                        let name = take_pwstr(name_ptr);
                        let value = take_pwstr(val_ptr);
                        if value.is_empty() {
                            continue;
                        }
                        if matches!(
                            name.as_str(),
                            "SAPISID" | "__Secure-3PAPISID" | "__Secure-1PAPISID"
                        ) {
                            signed_in = true;
                        }
                        let domain = if unsafe { cookie.Domain(&mut domain_ptr) }.is_ok() {
                            let d = take_pwstr(domain_ptr);
                            if d.is_empty() {
                                "music.youtube.com".to_string()
                            } else {
                                d
                            }
                        } else {
                            "music.youtube.com".to_string()
                        };

                        let mut expires_secs = 0.0f64;
                        let expires = if unsafe { cookie.Expires(&mut expires_secs) }.is_ok()
                            && expires_secs > 0.0
                        {
                            Some(expires_secs as u64)
                        } else {
                            None
                        };

                        captured.push(serde_json::json!({
                            "name": name,
                            "value": value,
                            "domain": domain,
                            "expires": expires,
                        }));
                    }

                    if !signed_in {
                        cookies_state.borrow_mut().busy = false;
                        return Ok(());
                    }

                    print_session_json(captured, auth_user, visitor_data);
                    let mut s = cookies_state.borrow_mut();
                    s.exit_code = EXIT_OK;
                    unsafe { PostQuitMessage(0) };
                    Ok(())
                },
            ));

            let origin = HSTRING::from(MUSIC_ORIGIN);
            unsafe { cookie_manager.GetCookies(&origin, &cookies_handler) }
        },
    ));

    if let Err(error) = unsafe { webview.ExecuteScript(&script, &script_handler) } {
        eprintln!("kuromusic-login: ExecuteScript failed ({error})");
        state.borrow_mut().busy = false;
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_SIZE => {
            STATE.with(|slot| {
                if let Some(state) = slot.borrow().as_ref() {
                    if let Some(controller) = state.borrow().controller.as_ref() {
                        let mut rect = RECT::default();
                        let _ = GetClientRect(hwnd, &mut rect);
                        let _ = controller.SetBounds(rect);
                    }
                }
            });
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_CAPTURE_ID {
                let _ = KillTimer(Some(hwnd), TIMER_CAPTURE_ID);
                let _ = PostMessageW(Some(hwnd), WM_CAPTURE_NOW, WPARAM(0), LPARAM(0));
            } else if wparam.0 == TIMER_TIMEOUT_ID {
                let _ = KillTimer(Some(hwnd), TIMER_TIMEOUT_ID);
                STATE.with(|slot| {
                    if let Some(state) = slot.borrow().as_ref() {
                        state.borrow_mut().exit_code = EXIT_TIMEOUT;
                    }
                });
                PostQuitMessage(0);
            }
            LRESULT(0)
        }
        WM_CAPTURE_NOW => {
            let state = STATE.with(|slot| slot.borrow().as_ref().map(Rc::clone));
            if let Some(state) = state {
                capture(state);
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            STATE.with(|slot| {
                if let Some(state) = slot.borrow().as_ref() {
                    state.borrow_mut().exit_code = EXIT_CANCELLED;
                }
            });
            PostQuitMessage(0);
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
