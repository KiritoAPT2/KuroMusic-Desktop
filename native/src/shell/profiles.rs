// profiles, the who's listening screen when the app opens with more than one person or a passcode, the passcode pad, and the profiles page in settings

use super::settings::{action_pill, card_group, page_title, row_divider, section_title};
use super::settings_prefs::{
    animations_enabled, ensure_profile_card_meta, profile_avatar_path, profile_joined_label, profile_name, set_pref,
};
use super::Shell;
use crate::backend::{ProfileEdit, ProfileNews};
use crate::gfx::{Color, Fill, Gpu, ImageId, Rect, Renderer, Scene, TextSystem};
use crate::theme::{bold, font, TEXT, TEXT_SECONDARY, TEXT_TERTIARY};
use crate::ui::{col, div, icon, id, id_at, image, paint, row, sub, text, Curve, El, Id, Painter, Ui};
use crate::widgets::{bounce, hover, text_field, TextFieldOpts};
use kuro_core::profiles::{Check, Profile, Registry, PASSCODE_LENGTH};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

// what a right passcode leads to, into the app as this profile or a restart into another one
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Then {
    Enter,
    Switch,
}

// the passcode being typed while setting one up, first the new code and then the same again
#[derive(Clone, Debug, PartialEq, Eq)]
enum Setup {
    First,
    Again(String),
}

#[derive(Default)]
pub(crate) struct ProfilesUi {
    pub registry: Registry,
    // the who's listening screen covers the app until someone's picked
    pub gate: bool,
    // the profile whose passcode is being typed, and what happens once it's right
    asking: Option<(String, Then)>,
    pin: String,
    note: Option<String>,
    checking: bool,
    shake_at: f32,
    // the settings page's state, a new profile's name, the open one's new name, a passcode being set up, and a delete waiting for its second press
    new_name: String,
    rename: Option<String>,
    setup: Option<Setup>,
    setup_pin: String,
    delete_armed: Option<String>,
    // synced or picked avatar texture (reused on the profile card and left rail button)
    avatar_path: Option<String>,
    pub(crate) avatar_tex: Option<ImageId>,
    avatar_rx: Option<mpsc::Receiver<Option<PathBuf>>>,
    picked_avatar: Option<String>,
    // inline edit draft opened from the card name pencil icon
    editing_name: Option<String>,
}

impl ProfilesUi {
    // reads the list at start, and more than one person or a passcode on the open profile puts the gate up
    pub fn load(&mut self) {
        self.registry = kuro_core::profiles::load();
        let active_locked = self.active().is_some_and(Profile::locked);
        self.gate = self.registry.profiles.len() > 1 || active_locked;
    }

    pub fn active(&self) -> Option<&Profile> {
        self.registry.profiles.iter().find(|p| p.id == self.registry.active)
    }

    pub(crate) fn sync_resources(
        &mut self,
        gpu: &Gpu,
        renderer: &mut Renderer,
        settings: &kuro_core::library::AppSettings,
    ) {
        if let Some(rx) = &self.avatar_rx {
            if let Ok(picked) = rx.try_recv() {
                self.avatar_rx = None;
                if let Some(path) = picked {
                    let path_str = path.to_string_lossy().to_string();
                    if let Some(old) = self.avatar_tex.take() {
                        renderer.remove_image(old);
                    }
                    self.avatar_tex = load_avatar_file(gpu, renderer, &path);
                    self.avatar_path = Some(path_str.clone());
                    self.picked_avatar = Some(path_str);
                }
            }
        }

        let desired_path = profile_avatar_path(settings);
        if desired_path != self.avatar_path && self.picked_avatar.is_none() {
            if let Some(old) = self.avatar_tex.take() {
                renderer.remove_image(old);
            }
            self.avatar_tex = desired_path.as_deref().and_then(|p| load_avatar_file(gpu, renderer, Path::new(p)));
            self.avatar_path = desired_path;
        }

    }
}

pub(crate) fn load_avatar_file(gpu: &Gpu, renderer: &mut Renderer, path: &Path) -> Option<ImageId> {
    let img = image::open(path).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let side = w.min(h);
    let cropped = image::imageops::crop_imm(&img, (w - side) / 2, (h - side) / 2, side, side).to_image();
    let resized = image::imageops::resize(&cropped, 256, 256, image::imageops::FilterType::CatmullRom);
    let mut rgba = resized.into_raw();
    for px in rgba.chunks_exact_mut(4) {
        let a = px[3] as u32;
        if a < 255 {
            px[0] = ((px[0] as u32 * a + 127) / 255) as u8;
            px[1] = ((px[1] as u32 * a + 127) / 255) as u8;
            px[2] = ((px[2] as u32 * a + 127) / 255) as u8;
        }
    }
    Some(renderer.upload_image_premul(gpu, 256, 256, &rgba))
}

#[derive(Default)]
pub(crate) struct CardEdits {
    pub save_name: Option<String>,
    pub cancel_name: bool,
}

pub(crate) struct IdCardProps<'a> {
    pub name: String,
    pub joined_label: String,
    pub avatar: Option<ImageId>,
    pub avatar_click_id: Option<Id>,
    pub show_edit_hint: bool,
    pub edit_name: Option<&'a mut String>,
    pub width: f32,
    pub time: f32,
    pub anim: bool,
}

fn mini_icon_btn<'a>(ui: &mut Ui, btn_id: Id, ic: &'static str, bg: Color, fg: Color) -> El<'a> {
    let h = hover(ui, btn_id);
    row()
        .id(btn_id)
        .size(22.0, 22.0)
        .radius(11.0)
        .center()
        .no_shrink()
        .bg(Color::rgba(bg.r, bg.g, bg.b, (bg.a + 0.14 * h).min(1.0)))
        .child(icon(ic, 11.0, fg))
}

// KuroMusic profile card: black glass with a soft sheen, the pastel waves logo, avatar, editable name and join date
pub(crate) fn id_card<'a>(ui: &mut Ui, mut props: IdCardProps<'_>) -> (El<'a>, CardEdits) {
    let width = if props.width > 0.0 { props.width } else { 400.0 };
    let height = (width / 1.89).round();
    let unit = width / 400.0;
    let radius = 24.0;
    let primary = Color::WHITE;
    let muted = Color::WHITE.with_alpha(0.62);
    let violet = Color::hex(0xc4b5fd);
    let avatar_bg = Color::hex(0x222226);
    let time = if props.anim { props.time } else { 0.0 };

    let backdrop = paint(move |p: &mut Painter<'_>, r: Rect| {
        p.scene.fill(
            r,
            radius,
            Fill::Linear {
                from: (r.x, r.y),
                to: (r.right(), r.bottom()),
                start: Color::hex(0x1c1c20),
                end: Color::hex(0x0a0a0c),
            },
        );
        p.scene.push_clip(r, radius);
        let drift = (time * 0.35).sin() * 0.04;
        p.scene.fill(
            r,
            0.0,
            Fill::Radial {
                center: (r.right() - r.w * 0.10 + drift, r.y + r.h * 0.06),
                radius: (r.w * 0.62, r.h * 1.0),
                inner: Color::WHITE.with_alpha(0.07),
                outer: Color::TRANSPARENT,
                eased: true,
            },
        );
        p.scene.fill(
            r,
            radius,
            Fill::Linear {
                from: (r.x, r.y),
                to: (r.x, r.bottom()),
                start: Color::WHITE.with_alpha(0.06),
                end: Color::TRANSPARENT,
            },
        );
        p.scene.pop_clip();
    })
    .absolute(Some(0.0), Some(0.0), Some(0.0), Some(0.0));

    let avatar_el = {
        let sz = (unit * 92.0).round().clamp(80.0, 108.0);
        let rad = sz * 0.5;
        let (click_hover, click_scale) = if let Some(cid) = props.avatar_click_id {
            (hover(ui, cid), bounce(ui, cid, 1.04, 0.95))
        } else {
            (0.0, 1.0)
        };
        let mut inner = if let Some(tex) = props.avatar {
            div().size(sz, sz).radius(rad).clip().no_shrink().child(image(tex).w_full().h_full().radius(rad))
        } else {
            row()
                .size(sz, sz)
                .radius(rad)
                .center()
                .no_shrink()
                .bg(avatar_bg)
                .child(icon(if props.avatar_click_id.is_some() { "plus" } else { "profile" }, 32.0, violet))
        };
        if let Some(cid) = props.avatar_click_id {
            inner = inner
                .id(cid)
                .scale(click_scale)
                .stroke(1.5, Color::WHITE.with_alpha(0.14 + 0.34 * click_hover));
        }
        inner
    };

    let display_name = if props.name.trim().is_empty() {
        "Stranger".to_string()
    } else {
        props.name.trim().to_string()
    };

    let mut edits = CardEdits::default();

    let name_row = if let Some(draft) = props.edit_name.as_deref_mut() {
        let (field, _, submitted) = text_field(
            ui,
            id("pf-card-name-input"),
            draft,
            TextFieldOpts {
                placeholder: "Name",
                max_len: 32,
                font_size: 14.0,
                height: 28.0,
                radius: 8.0,
                bg: Some(Color::BLACK.with_alpha(0.35)),
                ..TextFieldOpts::default()
            },
        );
        if submitted || ui.clicked(id("pf-card-name-save")) {
            edits.save_name = Some(draft.trim().to_string());
        }
        if ui.clicked(id("pf-card-name-cancel")) {
            edits.cancel_name = true;
        }
        row()
            .w_full()
            .align_center()
            .gap(5.0)
            .child(div().grow(1.0).min_w(0.0).child(field))
            .child(mini_icon_btn(ui, id("pf-card-name-save"), "check", Color::WHITE.with_alpha(0.18), primary))
            .child(mini_icon_btn(ui, id("pf-card-name-cancel"), "close", Color::WHITE.with_alpha(0.08), muted))
    } else if props.show_edit_hint {
        let btn_id = id("pf-card-edit-name");
        let h = hover(ui, btn_id);
        row()
            .id(btn_id)
            .align_center()
            .gap(6.0)
            .px(6.0)
            .py(2.0)
            .margin(-2.0, 0.0, -2.0, -6.0)
            .radius(8.0)
            .bg(Color::WHITE.with_alpha(0.09 * h))
            .child(text(display_name, bold((unit * 22.0).clamp(19.0, 24.0), primary).lines(1)))
            .child(icon("edit", (unit * 12.0).clamp(11.0, 14.0), primary.with_alpha(0.70 + 0.30 * h)))
    } else {
        row()
            .align_center()
            .gap(6.0)
            .child(text(display_name, bold((unit * 22.0).clamp(19.0, 24.0), primary).lines(1)))
    };

    let brand_row = row()
        .w_full()
        .align_center()
        .justify_between()
        .child(
            row()
                .align_center()
                .gap((unit * 8.0).clamp(7.0, 10.0))
                .child(icon("kuro", (unit * 18.0).clamp(16.0, 20.0), violet))
                .child(text("KUROMUSIC", bold((unit * 10.5).clamp(9.5, 12.0), muted).tracking(0.16))),
        )
        .child(text("PROFILE", bold((unit * 9.5).clamp(9.0, 11.0), Color::WHITE.with_alpha(0.38)).tracking(0.12)));

    let left = col()
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .pad(unit * 20.0, unit * 18.0, unit * 20.0, unit * 22.0)
        .justify_between()
        .child(brand_row)
        .child(
            row()
                .w_full()
                .align_center()
                .gap(unit * 16.0)
                .child(avatar_el)
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(4.0)
                        .child(name_row)
                        .child(text(crate::i18n::tr(format!("Member since {}", props.joined_label).into()), font((unit * 11.5).clamp(10.5, 13.0), muted).lines(1))),
                ),
        );

    let card = row()
        .w(width)
        .h(height)
        .radius(radius)
        .clip()
        .stroke(1.2, Color::WHITE.with_alpha(0.14))
        .child(backdrop)
        .child(left);
    (card, edits)
}

impl Shell {
    // the home greets with the active profile's name, the one the profile page shows and renaming changes, and with onboarding's name or the computer's when it has none
    pub(crate) fn refresh_greeting(&mut self) {
        let name = self.profiles.active().map(|p| p.name.trim().to_string()).filter(|n| !n.is_empty());
        let name = name.unwrap_or_else(|| super::settings_prefs::profile_name(&self.settings));
        self.home.set_greeting_name(&name);
    }
}

impl Shell {
    pub(crate) fn accept_profiles(&mut self, news: ProfileNews) {
        let ui = &mut self.profiles;
        match news {
            ProfileNews::Changed(reg) => {
                ui.registry = reg;
                ui.setup = None;
                ui.setup_pin.clear();
                ui.new_name.clear();
                ui.delete_armed = None;
                self.refresh_greeting();
            }
            ProfileNews::Failed(message) => self.toast(message),
            ProfileNews::Checked { id, result } => {
                ui.checking = false;
                let Some((asked, then)) = ui.asking.clone().filter(|(a, _)| *a == id) else { return };
                match result {
                    Check::Right => {
                        ui.asking = None;
                        ui.pin.clear();
                        ui.note = None;
                        match then {
                            Then::Enter => ui.gate = false,
                            Then::Switch => self.restart_as(&asked),
                        }
                    }
                    Check::Wrong { tries_left } => {
                        ui.pin.clear();
                        ui.shake_at = self.clock_at;
                        ui.note = Some(match tries_left {
                            0 => "That's not it.".into(),
                            1 => "That's not it. One more try before a short wait.".into(),
                            n => format!("That's not it. {n} tries left."),
                        });
                    }
                    Check::Waiting { until_ms } => {
                        ui.pin.clear();
                        let secs = ((until_ms - chrono_now()) / 1000).max(1);
                        ui.note = Some(if secs >= 90 { format!("Too many tries. Wait {} minutes.", (secs + 59) / 60) } else { format!("Too many tries. Wait {secs} seconds.") });
                    }
                }
            }
        }
    }

    // picking the open profile just goes in, another one restarts the app as it, and a passcode is asked for first either way
    fn choose_profile(&mut self, id: String) {
        let Some(p) = self.profiles.registry.profiles.iter().find(|p| p.id == id).cloned() else { return };
        let then = if p.id == self.profiles.registry.active { Then::Enter } else { Then::Switch };
        if p.locked() {
            self.profiles.asking = Some((p.id, then));
            self.profiles.pin.clear();
            self.profiles.note = None;
            return;
        }
        match then {
            Then::Enter => self.profiles.gate = false,
            Then::Switch => self.restart_as(&p.id),
        }
    }

    // the next start opens this profile, so the app closes and opens itself again into it
    fn restart_as(&mut self, id: &str) {
        if let Err(message) = kuro_core::profiles::set_active(id) {
            self.toast(message);
            return;
        }
        match std::env::current_exe().map(|exe| std::process::Command::new(exe).arg("--wait-instance").spawn()) {
            Ok(Ok(_)) => self.window_request = Some(super::WindowRequest::Quit),
            _ => self.toast("Close and open KuroMusic again to switch profiles.".into()),
        }
    }

    // a digit from the pad or the keyboard, and six of them check the passcode
    fn pin_digit(&mut self, d: char) {
        let ui = &mut self.profiles;
        if ui.checking || ui.pin.len() >= PASSCODE_LENGTH {
            return;
        }
        ui.pin.push(d);
        if ui.pin.len() == PASSCODE_LENGTH {
            if let Some((id, _)) = ui.asking.clone() {
                ui.checking = true;
                self.backend.profile(ProfileEdit::Check { id, code: ui.pin.clone() });
            }
        }
    }
}

fn chrono_now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

// a round badge with the first letter, tinted the profile's colour
fn avatar<'a>(p: &Profile, size: f32) -> El<'a> {
    let tint = if p.tint == 0 { Color::hex(0x8e8e93) } else { Color::hex(p.tint) };
    let letter: String = p.name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_else(|| "?".into());
    row()
        .size(size, size)
        .radius(size * 0.5)
        .center()
        .no_shrink()
        .bg_vertical(tint, Color::rgba(tint.r * 0.55, tint.g * 0.55, tint.b * 0.55, 1.0))
        .child(text(letter, bold(size * 0.42, Color::WHITE)))
}

// the who's listening screen, over everything until someone's picked
pub(super) fn draw_gate(shell: &mut Shell, ui: &mut Ui, scene: &mut Scene, text_system: &mut TextSystem, w: f32, h: f32) {
    let open = ui.flag(id("profile-gate"), shell.profiles.gate, if shell.profiles.gate { 0.01 } else { 0.5 });
    if open < 0.001 {
        return;
    }
    let profiles: Vec<Profile> = shell.profiles.registry.profiles.clone();
    if shell.profiles.asking.is_none() {
        for (i, p) in profiles.iter().enumerate() {
            if ui.clicked(id_at("gate-profile", i)) {
                shell.choose_profile(p.id.clone());
            }
        }
    }
    let full = Rect::new(0.0, 0.0, w, h);
    scene.fill(full, 0.0, Color::BLACK.with_alpha(open));
    let content = match shell.profiles.asking.clone() {
        Some((asked, _)) => passcode_pad(shell, ui, &profiles, &asked),
        None => {
            let mut cards = row().gap(28.0).justify_center().wrap();
            for (i, p) in profiles.iter().enumerate() {
                let me = id_at("gate-profile", i);
                let lit = hover(ui, me);
                let press = bounce(ui, me, 1.05, 0.95);
                cards = cards.child(
                    col()
                        .id(me)
                        .w(150.0)
                        .gap(14.0)
                        .align_center()
                        .scale(press)
                        .child(avatar(p, 120.0).shadow(14.0 + 10.0 * lit, 40.0, Color::BLACK.with_alpha(0.5)).stroke(3.0, Color::WHITE.with_alpha(0.7 * lit)))
                        .child(row().gap(6.0).align_center().child(text(p.name.clone(), bold(17.0, Color::WHITE.with_alpha(0.75 + 0.25 * lit)).lines(1))).child_if(p.locked(), || icon("lock", 13.0, TEXT_SECONDARY))),
                );
            }
            col().gap(42.0).align_center().child(text("Who's listening?", bold(46.0, TEXT).tracking(-0.05))).child(cards)
        }
    };
    let layer = col().id(id("gate-cover")).w_full().h_full().center().opacity(open).scale(1.0 + 0.04 * (1.0 - open)).child(content);
    ui.render(scene, text_system, layer, full);
}

// the passcode pad with the profile, six dots, a number pad and what the last try said
fn passcode_pad<'a>(shell: &mut Shell, ui: &mut Ui, profiles: &[Profile], asked: &str) -> El<'a> {
    // the keyboard types into the pad while it shows, digits, backspace and escape
    ui.focus(id("pin-input"));
    let typed = std::mem::take(&mut ui.input.typed);
    for c in typed.chars().filter(char::is_ascii_digit) {
        shell.pin_digit(c);
    }
    if (ui.input.backspace || ui.clicked(id("pin-del"))) && !shell.profiles.checking {
        shell.profiles.pin.pop();
    }
    for d in 0..10 {
        if ui.clicked(id_at("pin-key", d)) {
            shell.pin_digit(char::from(b'0' + d as u8));
        }
    }
    if ui.clicked(id("pin-cancel")) || ui.input.escape {
        shell.profiles.asking = None;
        shell.profiles.pin.clear();
        shell.profiles.note = None;
    }
    let Some(p) = profiles.iter().find(|p| p.id == asked) else { return col() };
    let filled = shell.profiles.pin.len();
    // a wrong code shakes the dots, settling on a spring over half a second
    let since = shell.clock_at - shell.profiles.shake_at;
    let shake = if since < 0.5 { (since * 40.0).sin() * 12.0 * (1.0 - since / 0.5) } else { 0.0 };
    if since < 0.5 {
        ui.keep_moving();
    }
    let mut dots = row().gap(14.0).offset(shake, 0.0);
    for i in 0..PASSCODE_LENGTH {
        let on = ui.anim(sub(id("pin-dot"), i as u64), if i < filled { 1.0 } else { 0.0 }, 0.18, Curve::Ios);
        dots = dots.child(div().size(14.0, 14.0).radius(7.0).stroke(1.5, Color::WHITE.with_alpha(0.6)).child(div().size(14.0, 14.0).radius(7.0).bg(Color::WHITE).scale(on).opacity(on)));
    }
    let key = |ui: &mut Ui, me: Id, label: &'static str| {
        let lit = hover(ui, me);
        let press = bounce(ui, me, 1.04, 0.9);
        row().id(me).size(72.0, 72.0).radius(36.0).center().bg(Color::WHITE.with_alpha(0.1 + 0.1 * lit)).scale(press).child(text(label, bold(26.0, TEXT)))
    };
    const LABELS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
    let mut pad = col().gap(16.0);
    for line in [[1, 2, 3], [4, 5, 6], [7, 8, 9]] {
        let mut r = row().gap(22.0);
        for d in line {
            r = r.child(key(ui, id_at("pin-key", d), LABELS[d]));
        }
        pad = pad.child(r);
    }
    let del_lit = hover(ui, id("pin-del"));
    pad = pad.child(
        row()
            .gap(22.0)
            .child(div().size(72.0, 72.0))
            .child(key(ui, id_at("pin-key", 0), "0"))
            .child(row().id(id("pin-del")).size(72.0, 72.0).radius(36.0).center().bg(Color::WHITE.with_alpha(0.06 * del_lit)).child(icon("arrowLeft", 20.0, TEXT))),
    );
    let note = shell.profiles.note.clone().unwrap_or_else(|| if shell.profiles.checking { "Checking...".into() } else { format!("Enter {}'s passcode", p.name) });
    let cancel_lit = hover(ui, id("pin-cancel"));
    col()
        .gap(22.0)
        .align_center()
        .child(avatar(p, 88.0))
        .child(text(crate::i18n::tr(note.into()), font(15.0, if shell.profiles.note.is_some() { Color::hex(0xff8a80) } else { TEXT_SECONDARY })))
        .child(dots)
        .child(pad.margin(10.0, 0.0, 0.0, 0.0))
        .child(row().id(id("pin-cancel")).px(16.0).py(8.0).radius(999.0).bg(Color::WHITE.with_alpha(0.06 * cancel_lit)).child(text("Back", bold(14.0, TEXT_SECONDARY))))
}

fn apply_profile_name(shell: &mut Shell, me: Option<&Profile>, name: String, dirty: &mut bool) {
    if let Some(p) = me {
        shell.backend.profile(ProfileEdit::Rename { id: p.id.clone(), name: name.clone() });
    }
    shell.settings.profile_name = name.clone();
    set_pref(&mut shell.settings, &["profile", "name"], json!(name.clone()));
    shell.home.set_greeting_name(&name);
    shell.profiles.rename = None;
    *dirty = true;
}

// the profiles page in settings, the profile card, switching, names, passcodes and adding someone
pub(super) fn settings_page<'a>(shell: &mut Shell, ui: &mut Ui) -> El<'a> {
    let mut settings_dirty = ensure_profile_card_meta(&mut shell.settings);
    if let Some(picked) = shell.profiles.picked_avatar.take() {
        set_pref(&mut shell.settings, &["profile", "avatarPath"], json!(picked));
        set_pref(&mut shell.settings, &["profile", "avatarSynced"], json!(false));
        settings_dirty = true;
    }
    if ui.clicked(id("pf-card-avatar")) && shell.profiles.avatar_rx.is_none() {
        let (tx, rx) = mpsc::channel();
        let wake = shell.wake.clone();
        shell.profiles.avatar_rx = Some(rx);
        std::thread::spawn(move || {
            let picked = crate::system::pick_file_now("Choose profile picture", "Images", &["png", "jpg", "jpeg", "webp"]);
            let _ = tx.send(picked);
            wake();
        });
    }

    let first_phone = shell.link_state.as_ref().and_then(|s| s.devices.first()).map(|d| (d.id.clone(), d.name.clone()));
    if let Some((dev_id, dev_name)) = &first_phone {
        if ui.clicked(id("pf-sync-phone")) {
            shell.backend.link_sync(dev_id.clone());
            shell.toast(format!("Syncing from {dev_name}..."));
        }
    }

    let reg = shell.profiles.registry.clone();
    let active = reg.active.clone();
    let me_profile = reg.profiles.iter().find(|p| p.id == active).cloned();
    let card_name = {
        let saved = profile_name(&shell.settings);
        if !saved.is_empty() {
            saved
        } else {
            me_profile.as_ref().map(|p| p.name.clone()).unwrap_or_default()
        }
    };
    let joined_label = profile_joined_label(&shell.settings);
    let anim = animations_enabled(&shell.settings);

    let greeting_name = if card_name.trim().is_empty() { "friend".to_string() } else { card_name.trim().to_string() };
    let card_time = ui.time();

    if ui.clicked(id("pf-card-edit-name")) {
        shell.profiles.editing_name = Some(card_name.clone());
        ui.focus(id("pf-card-name-input"));
    }

    let mut editing_name = shell.profiles.editing_name.take();

    let (card_el, card_edits) = id_card(
        ui,
        IdCardProps {
            name: card_name,
            joined_label,
            avatar: shell.profiles.avatar_tex,
            avatar_click_id: Some(id("pf-card-avatar")),
            show_edit_hint: true,
            edit_name: editing_name.as_mut(),
            width: 400.0,
            time: card_time,
            anim,
        },
    );

    if let Some(next_name) = card_edits.save_name {
        if !next_name.is_empty() {
            apply_profile_name(shell, me_profile.as_ref(), next_name, &mut settings_dirty);
            shell.toast("Updated profile name.".into());
            editing_name = None;
        }
    } else if card_edits.cancel_name {
        editing_name = None;
    }
    shell.profiles.editing_name = editing_name;

    let sync_action = first_phone.as_ref().map(|(_, dev_name)| {
        row()
            .w_full()
            .justify_center()
            .child(action_pill(ui, id("pf-sync-phone"), format!("Sync from {dev_name}"), false, false))
    });

    // KuroMusic profile showcase header on a plain black panel with a quiet sheen
    let header_bg = paint(move |p: &mut Painter<'_>, r: Rect| {
        let radius = 24.0;
        p.scene.fill(r, radius, Color::hex(0x101012));
        p.scene.push_clip(r, radius);
        let drift = if anim { (card_time * 0.35).sin() * 0.04 } else { 0.0 };
        p.scene.fill(
            r,
            0.0,
            Fill::Radial {
                center: (r.x + r.w * 0.85 + drift, r.y + r.h * 0.05),
                radius: (r.w * 0.55, r.h * 0.95),
                inner: Color::WHITE.with_alpha(0.05),
                outer: Color::TRANSPARENT,
                eased: true,
            },
        );
        // soft elevation under the centered card
        let shadow_w = 400.0f32.min(r.w - 32.0);
        let shadow_h = shadow_w / 1.89;
        let sx = r.x + (r.w - shadow_w) * 0.5;
        let sy = r.y + 82.0;
        p.scene.soft(Rect::new(sx, sy + 6.0, shadow_w, shadow_h), 24.0, 18.0, Color::BLACK.with_alpha(0.55));
        p.scene.pop_clip();
    })
    .absolute(Some(0.0), Some(0.0), Some(0.0), Some(0.0));

    let showcase = col()
        .w_full()
        .radius(24.0)
        .clip()
        .pad(22.0, 22.0, 20.0, 22.0)
        .gap(16.0)
        .margin(0.0, 0.0, 18.0, 0.0)
        .stroke(1.0, Color::WHITE.with_alpha(0.06))
        .child(header_bg)
        .child(
            row()
                .w_full()
                .align_center()
                .gap(10.0)
                .child(icon("kuro", 22.0, Color::hex(0xc4b5fd)))
                .child(text(format!("Hey, {greeting_name}!"), bold(22.0, TEXT).tracking(-0.02).lines(1)).grow(1.0).min_w(0.0)),
        )
        .child(row().w_full().justify_center().child(card_el))
        .child_opt(sync_action);

    let mut list = card_group();
    for (i, p) in reg.profiles.iter().enumerate() {
        let here = p.id == active;
        let switch = id_at("pf-switch", i);
        let delete = id_at("pf-delete", i);
        if ui.clicked(switch) {
            shell.settings_ui.close(&shell.backend);
            shell.profiles.gate = true;
            shell.choose_profile(p.id.clone());
        }
        if ui.clicked(delete) {
            if shell.profiles.delete_armed.as_deref() == Some(p.id.as_str()) {
                shell.backend.profile(ProfileEdit::Delete(p.id.clone()));
            } else {
                shell.profiles.delete_armed = Some(p.id.clone());
            }
        }
        if i > 0 {
            list = list.child(row_divider());
        }
        let status = match (here, p.locked()) {
            (true, true) => "This profile · Passcode on",
            (true, false) => "This profile",
            (false, true) => "Passcode on",
            (false, false) => "",
        };
        let armed = shell.profiles.delete_armed.as_deref() == Some(p.id.as_str());
        let mut r = row()
            .w_full()
            .px(14.0)
            .py(12.0)
            .gap(14.0)
            .align_center()
            .child(avatar(p, 40.0))
            .child(col().grow(1.0).min_w(0.0).gap(2.0).child(text(p.name.clone(), bold(14.5, TEXT).lines(1))).child_if(!status.is_empty(), || text(status, font(12.5, TEXT_SECONDARY))));
        if !here {
            r = r.child(action_pill(ui, switch, "Switch", false, false));
            if p.id != kuro_core::profiles::PRIMARY {
                r = r.child(action_pill(ui, delete, if armed { "Press again to delete" } else { "Delete" }, true, false));
            }
        }
        list = list.child(r);
    }

    // the open profile's name and passcode
    let mut mine = card_group().pad(14.0, 14.0, 14.0, 14.0).gap(12.0);
    if let Some(p) = &me_profile {
        let name = shell.profiles.rename.get_or_insert_with(|| p.name.clone());
        let (field, _, submitted) = text_field(ui, id("pf-name"), name, TextFieldOpts { placeholder: "Name", max_len: 32, ..TextFieldOpts::default() });
        let save = id("pf-name-save");
        let changed = shell.profiles.rename.as_deref().is_some_and(|n| n.trim() != p.name && !n.trim().is_empty());
        if (ui.clicked(save) || submitted) && changed {
            let trimmed = shell.profiles.rename.clone().unwrap_or_default().trim().to_string();
            apply_profile_name(shell, Some(p), trimmed, &mut settings_dirty);
        }
        mine = mine.child(row().gap(10.0).child(div().grow(1.0).min_w(0.0).child(field)).child_if(changed, || action_pill(ui, save, "Save", false, true)));

        let (set, clear) = (id("pf-pass-set"), id("pf-pass-clear"));
        if ui.clicked(set) {
            shell.profiles.setup = Some(Setup::First);
            shell.profiles.setup_pin.clear();
        }
        if ui.clicked(clear) {
            shell.backend.profile(ProfileEdit::Passcode { id: p.id.clone(), code: None });
        }
        match shell.profiles.setup.clone() {
            None => {
                let mut actions = row().gap(10.0).child(action_pill(ui, set, if p.locked() { "Change passcode" } else { "Add a passcode" }, false, false));
                if p.locked() {
                    actions = actions.child(action_pill(ui, clear, "Remove passcode", true, false));
                }
                mine = mine.child(actions);
            }
            Some(stage) => {
                let placeholder = if stage == Setup::First { "New six-digit passcode" } else { "Type it again" };
                let (field, _, _) = text_field(ui, id("pf-pass"), &mut shell.profiles.setup_pin, TextFieldOpts { placeholder, max_len: PASSCODE_LENGTH, digits_only: true, ..TextFieldOpts::default() });
                if shell.profiles.setup_pin.len() == PASSCODE_LENGTH {
                    let code = std::mem::take(&mut shell.profiles.setup_pin);
                    match stage {
                        Setup::First => shell.profiles.setup = Some(Setup::Again(code)),
                        Setup::Again(first) if first == code => {
                            shell.backend.profile(ProfileEdit::Passcode { id: p.id.clone(), code: Some(code) });
                            shell.toast("Passcode set. It's asked for whenever KuroMusic opens as you.".into());
                        }
                        Setup::Again(_) => {
                            shell.profiles.setup = Some(Setup::First);
                            shell.toast("Those didn't match. Try once more.".into());
                        }
                    }
                }
                mine = mine.child(field);
            }
        }
    }

    if settings_dirty {
        shell.backend.update_settings(shell.settings.clone());
    }

    // someone new
    let create = id("pf-create");
    let (field, _, submitted) = text_field(ui, id("pf-new"), &mut shell.profiles.new_name, TextFieldOpts { placeholder: "Their name", max_len: 32, ..TextFieldOpts::default() });
    let ready = !shell.profiles.new_name.trim().is_empty();
    if (ui.clicked(create) || submitted) && ready {
        shell.backend.profile(ProfileEdit::Create(shell.profiles.new_name.trim().to_string()));
    }
    let add = card_group().pad(14.0, 14.0, 14.0, 14.0).child(row().gap(10.0).child(div().grow(1.0).min_w(0.0).child(field)).child(action_pill(ui, create, "Add", false, ready)));

    col()
        .w_full()
        .child(page_title("Profiles"))
        .child(showcase)
        .child(list)
        .child(section_title("You"))
        .child(mine)
        .child(section_title("Add someone"))
        .child(add)
        .child(text("Each profile has its own library, settings, logins and paired devices.", font(12.5, TEXT_TERTIARY)).margin(10.0, 0.0, 0.0, 8.0))
}
