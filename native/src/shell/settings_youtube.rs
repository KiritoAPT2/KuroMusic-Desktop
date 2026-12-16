// the youtube music account page in settings
//
// signing in is optional and stays off until someone asks for it, so everything here is
// written to read well as a guest. the page never sees the cookies: the backend keeps them
// in the system keychain and only reports whether an account is connected, under which name
// and in which kind of store, which is all the row needs to draw

use super::settings::{action_pill, back_button, card_group, light_badge, page_title, row_divider};
use super::Shell;
use crate::gfx::Color;
use crate::theme::{bold, font, TEXT, TEXT_SECONDARY};
use crate::ui::{col, div, id, row, text, El, Ui};
use kuro_core::youtube::login::AccountStatus;

const GREEN: Color = Color::hex(0x4ade80);

#[derive(Default)]
pub(crate) struct YoutubeUi {
    // what the backend last said, and whether a window is open right now
    pub status: Option<AccountStatus>,
    pub connecting: bool,
    // a message from the last attempt, and whether it is a problem
    pub note: Option<(String, bool)>,
    pub loaded: bool,
}

impl YoutubeUi {
    pub fn reset(&mut self) {
        self.loaded = false;
    }

    // the one line the integrations hub shows without opening anything
    pub fn summary(&self) -> (String, bool) {
        if self.connecting {
            return (crate::i18n::tr("Waiting for the sign-in window".into()).into_owned(), false);
        }
        let Some(status) = self.status.as_ref() else {
            return (crate::i18n::tr("Checking...".into()).into_owned(), false);
        };
        if status.expired {
            return (crate::i18n::tr("Session expired \u{b7} reconnect".into()).into_owned(), false);
        }
        if !status.signed_in {
            return (crate::i18n::tr("Not connected".into()).into_owned(), false);
        }
        let name = status
            .name
            .clone()
            .unwrap_or_else(|| crate::i18n::tr("Connected".into()).into_owned());
        if status.expires_soon {
            return (crate::i18n::tr(format!("{name} \u{b7} expires soon").into()).into_owned(), true);
        }
        (name, true)
    }
}

pub(super) fn accept(shell: &mut Shell, news: crate::backend::YoutubeNews) {
    use crate::backend::YoutubeNews;
    let ui = &mut shell.settings_ui.youtube;
    match news {
        YoutubeNews::Status(status) => {
            // a session youtube has stopped accepting is worth one word, so browsing that
            // suddenly looks anonymous doesn't read as a bug
            let lost = status.expired && !ui.status.as_ref().is_some_and(|last| last.expired);
            // a brand new account changes what home recommends, so it's fetched again
            let gained = status.signed_in && !ui.status.as_ref().is_some_and(|last| last.signed_in);
            ui.connecting = false;
            ui.loaded = true;
            ui.status = Some(status);
            if gained {
                shell.backend.home();
            }
            if lost {
                shell.toast(crate::i18n::tr(
                    "YouTube stopped accepting your account, so KuroMusic went back to browsing as a guest. Connect again in Settings \u{b7} Integrations.".into(),
                ).into_owned());
            }
        }
        YoutubeNews::SigningIn => ui.connecting = true,
        YoutubeNews::Cancelled => {
            ui.connecting = false;
            ui.note = Some(("Signing in was cancelled.".to_string(), false));
        }
        YoutubeNews::Failed(message) => {
            ui.connecting = false;
            ui.note = Some((message, true));
        }
    }
}

// the whole right-hand side of the integrations page for this account
pub(super) fn page<'a>(shell: &mut Shell, ui: &mut Ui) -> El<'a> {
    if !shell.settings_ui.youtube.loaded {
        shell.settings_ui.youtube.loaded = true;
        shell.backend.yt_status();
    }
    if ui.clicked(id("yt-connect")) && !shell.settings_ui.youtube.connecting {
        shell.settings_ui.youtube.note = None;
        shell.settings_ui.youtube.connecting = true;
        shell.backend.yt_connect();
    }
    if ui.clicked(id("yt-signout")) {
        shell.settings_ui.youtube.note = None;
        shell.backend.yt_sign_out();
    }

    let connecting = shell.settings_ui.youtube.connecting;
    let status = shell.settings_ui.youtube.status.clone();
    let note = shell.settings_ui.youtube.note.clone();

    let (line, live) = shell.settings_ui.youtube.summary();
    let expired = status.as_ref().is_some_and(|status| status.expired);
    let signed_in = status.as_ref().is_some_and(|status| status.signed_in);
    let keychain = status.as_ref().map_or(true, |status| status.where_.is_keychain());
    let connect_label = if signed_in || expired { "Reconnect" } else { "Connect" };

    let badge = light_badge("music");
    let head = row()
        .w_full()
        .pad(16.0, 18.0, 16.0, 18.0)
        .gap(14.0)
        .child(badge)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(3.0)
                .child(row().gap(7.0).align_center().child(text("YouTube Music", bold(15.5, TEXT))).child_if(live, || div().size(7.0, 7.0).radius(3.5).bg(GREEN)))
                .child(text(line.clone(), font(12.5, TEXT_SECONDARY).lines(1))),
        );

    let buttons = row()
        .gap(8.0)
        .child(action_pill(ui, id("yt-connect"), connect_label, false, true))
        .child_if(signed_in || expired, || action_pill(ui, id("yt-signout"), "Sign out", true, false));

    let mut card = card_group().child(head).child(row_divider());
    card = card.child(
        col()
            .w_full()
            .pad(16.0, 18.0, 12.0, 18.0)
            .gap(10.0)
            .child(text(
                if connecting {
                    "Finish signing in on the window that just opened. It closes on its own once your account is ready, and nothing from it stays on disk."
                } else if keychain {
                    "Your session is signed with your account's own cookies and kept in this computer's keychain, unlocked only while you are logged in. It is never written to your library, an exported backup, or a paired phone."
                } else {
                    "No keychain was found, so the session is kept in a file only your user can read. It is never written to your library, an exported backup, or a paired phone."
                },
                font(12.5, TEXT_SECONDARY).line_height(1.45),
            ))
            .child(buttons),
    );

    let mut page = col()
        .w_full()
        .gap(10.0)
        .child(back_button(ui, id("int-back"), "Integrations"))
        .child(page_title("YouTube Music"))
        .child(text(
            "Connect your account so home, search and recommendations follow your own listening instead of a guest's. Your YouTube Music playlists aren't brought into the library yet.",
            font(13.0, TEXT_SECONDARY).line_height(1.45),
        ).margin(0.0, 0.0, 6.0, 4.0))
        .child(card);

    if let Some((message, problem)) = note {
        page = page.child(
            text(
                crate::i18n::tr(message.into()).into_owned(),
                font(12.5, if problem { Color::hex(0xff7b72) } else { TEXT_SECONDARY }),
            )
            .margin(10.0, 0.0, 0.0, 8.0),
        );
    }

    if expired {
        page = page.child(
            text(
                "YouTube stopped accepting the session, so it was deleted and the app went back to guest browsing. Reconnect to bring your library back.",
                font(12.5, TEXT_SECONDARY).line_height(1.45),
            )
            .margin(8.0, 0.0, 0.0, 8.0),
        );
    }

    page
}
