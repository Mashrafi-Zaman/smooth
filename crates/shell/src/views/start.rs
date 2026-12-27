//! Start and search are one panel: typing turns the first into the second.
use crate::state::*;
use crate::ui::*;
use smooth_compose::Align;
use smooth_core::color::rgb;
use smooth_core::config::{StartAllView, StartMenuStyle};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const PAD: f32 = 18.0;
const COLS: usize = 6;
const TILE: f32 = 92.0;
// FORK: Dimensions for the redesigned Windows 11 Start menu layout.
const WIN11_PAD: f32 = 24.0;
const WIN11_COLS: usize = 5;
const WIN11_TILE_H: f32 = 98.0;
const WIN11_ROW_H: f32 = 44.0;
const WIN11_HEAD_H: f32 = 34.0;
const WIN11_ALL_HEAD_H: f32 = 42.0;
const WIN11_GROUP_HEAD_H: f32 = 30.0;
const WIN11_GROUP_GAP: f32 = 18.0;
pub const ROWS: usize = 7;
const ROW: f32 = 50.0;
/// The card next to the results: its picture, names and button, and a line for everything else that can be done.
const CARD: f32 = 198.0;
const LINE: f32 = 34.0;

/// What is pinned in Start: the user's choice, or else the taskbar's pins.
pub fn pinned(st: &State) -> Vec<String> {
    match &st.cfg.bar.start_pins {
        Some(p) => p.clone(),
        None => st.pins().to_vec(),
    }
}
/// The apps listed below the pins.
fn listed(st: &State) -> &[smooth_platform::apps::App] {
    if st.cfg.search.all_apps {
        &st.apps
    } else {
        &[]
    }
}
fn searching(st: &State) -> bool {
    !st.draft(Field::Search).trim().is_empty()
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    if searching(st) {
        let list = (st.results.len().min(ROWS) as f32 * ROW).max(CARD + 3.0 * LINE);
        // Enough for any of them, so that it stays as it is while going through the list.
        let list = st.results.iter().take(ROWS).map(|h| CARD + h.more.len() as f32 * LINE).fold(list, f32::max);
        return (800.0f32.min(ctx.w - 24.0), PAD + 48.0 + 12.0 + list + 12.0 + 20.0 + PAD);
    }
    // FORK: Size for the redesigned Windows 11 Start menu layout.
    if st.cfg.search.start_menu_style == StartMenuStyle::Win11 {
        let pins = pinned(st).len().div_ceil(WIN11_COLS).clamp(1, 2) as f32;
        let all_preview = if listed(st).is_empty() { 0.0 } else { WIN11_ALL_HEAD_H + 3.2 * WIN11_TILE_H };
        let list = WIN11_HEAD_H + pins * WIN11_TILE_H + 14.0 + all_preview;
        return (640.0f32.min(ctx.w - 24.0), (WIN11_PAD + 44.0 + 18.0 + list + 10.0 + 40.0 + WIN11_PAD).min(ctx.h - 24.0));
    }
    let pins = pinned(st).len().div_ceil(COLS).clamp(1, 3) as f32;
    let recent = if st.cfg.search.recent { st.recent.len().min(6).div_ceil(2) as f32 } else { 0.0 };
    // Pins, recent files and the beginning of all apps, so that it is clear there is more below.
    let apps = if listed(st).is_empty() { 0.0 } else { 34.0 + 2.4 * TILE };
    let list = 30.0 + pins * TILE + if recent > 0.0 { 34.0 + recent * 48.0 } else { 0.0 } + apps;
    (640.0, (PAD + 48.0 + 12.0 + list + 10.0 + 40.0 + PAD).min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let win11 = st.cfg.search.start_menu_style == StartMenuStyle::Win11;
    let pad = if win11 && !searching(st) { WIN11_PAD } else { PAD };
    let mut a = ui.p.area().inset(pad, pad);
    let search_h = if win11 && !searching(st) { 44.0 } else { 48.0 };
    let top = a.cut_top(search_h);
    let hint = if win11 { tr("Search for apps, settings, and documents") } else { tr("Search apps, files and the web") };
    ui.field(top, Field::Search, hint, Some(g::SEARCH), if win11 { 14.5 } else { 15.0 });
    a.cut_top(if win11 && !searching(st) { 18.0 } else { 12.0 });
    if searching(st) {
        return results(ui, a);
    }
    let mut foot = a.cut_bottom(40.0);
    a.cut_bottom(10.0);
    let list = if win11 {
        win11_body_height(st)
    } else {
        30.0 + pinned(st).len().div_ceil(COLS).max(1) as f32 * TILE
            + if recent(st) > 0 { 34.0 + recent(st).div_ceil(2) as f32 * 48.0 } else { 0.0 }
            + if listed(st).is_empty() { 0.0 } else { 34.0 + listed(st).len().div_ceil(COLS) as f32 * TILE }
    };
    ui.out.body = Some((a, list));

    let me = foot.cut_left(260.0);
    let pic = rect(me.x, me.cy() - 15.0, 30.0, 30.0);
    ui.p.fill(pic, 15.0, c.accent);
    let name = if st.user.is_empty() { &st.cfg.general.name } else { &st.user };
    let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
    ui.center(&initial, pic, 13.5, 600, c.on_accent);
    ui.text(name, rect(pic.right() + 10.0, me.y, me.w - 40.0, me.h), 13.0, 600, c.text);
    ui.spot(me.inset(-4.0, 1.0), tr("Account settings"), 16.0, Act::Url("ms-settings:yourinfo".into()));
    for (gl, l, act) in [
        // Behind a menu, so that no single click turns the computer off.
        (g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))),
        (g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
        (g::SETTINGS, tr("Windows settings"), Act::Url("ms-settings:".into())),
    ] {
        let b = foot.cut_right(40.0);
        ui.icon_button(b.center(36.0, 36.0), gl, l, act).tip = Some(l.into());
    }
}
fn recent(st: &State) -> usize {
    if st.cfg.search.recent {
        st.recent.len().min(6)
    } else {
        0
    }
}

fn tile(ui: &mut Ui, r: Rect, id: &str) {
    let name = ui.st.app_name(id);
    let q = r.inset(4.0, 3.0);
    ui.spot(q, &name, 16.0, Act::Launch(id.into())).alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    let key = ui.st.cfg.bar.icons.get(id).map_or(id, |s| s.as_str());
    ui.picture(&IconRef::App(key.into()), rect(q.cx() - 20.0, q.y + 12.0, 40.0, 40.0));
    ui.center(&name, rect(q.x + 5.0, q.bottom() - 28.0, q.w - 10.0, 20.0), 12.0, 400, ui.c.text);
}

pub fn body(ui: &mut Ui) {
    // FORK: Dispatch between redesigned Windows 11 layout and upstream's original layout.
    if ui.st.cfg.search.start_menu_style == StartMenuStyle::Win11 {
        return win11_body(ui);
    }
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    ui.text(tr("Pinned"), a.cut_top(30.0).inset(6.0, 0.0), 13.0, 600, c.dim);
    let pins = pinned(st);
    if pins.is_empty() {
        ui.text(tr("Right-click an app to pin it here"), a.cut_top(TILE).inset(6.0, 0.0), 13.0, 400, c.faint);
    }
    for row in pins.chunks(COLS) {
        for (id, r) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)) {
            tile(ui, r, id);
        }
    }
    if recent(st) > 0 {
        ui.text(tr("Recent"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
        for row in st.recent[..recent(st)].chunks(2) {
            for ((name, path), mut r) in row.iter().zip(a.cut_top(48.0).columns(2, 6.0)) {
                r = r.inset(2.0, 2.0);
                ui.spot(r, name, 12.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
                r.cut_left(8.0);
                ui.picture(&IconRef::File(path.clone()), r.cut_left(28.0).center(26.0, 26.0));
                r.cut_left(10.0);
                ui.text(name, r, 12.5, 400, c.text);
            }
        }
    }
    // The list takes a moment after the start.
    if !listed(st).is_empty() {
        ui.text(tr("All apps"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
    }
    for row in listed(st).chunks(COLS) {
        for (app, r) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)) {
            tile(ui, r, &app.id);
        }
    }
}

fn results(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut foot = a.cut_bottom(20.0);
    for (key, what) in [("Enter", tr("Open")), ("Ctrl + Enter", tr("As administrator")), ("↑ ↓", tr("Choose")), ("Esc", tr("Close"))] {
        let w = ui.p.measure(key, 11.0, 600) + 12.0;
        let k = foot.cut_left(w);
        ui.p.fill(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot.cut_left(7.0);
        let w = ui.p.measure(what, 11.5, 400) + 18.0;
        ui.text(what, foot.cut_left(w), 11.5, 400, c.faint);
    }
    a.cut_bottom(12.0);
    let mut side = a.cut_right(a.w * 0.4);
    a.cut_right(14.0);
    if st.results.is_empty() {
        ui.empty(a, g::SEARCH, tr("Nothing found"), st.draft(Field::Search));
        return;
    }
    for (i, h) in st.results.iter().take(ROWS).enumerate() {
        let r = a.cut_top(ROW);
        let q = r.inset(0.0, 1.5);
        if i == st.selected {
            ui.out.ring = Some((q, 13.0));
        }
        let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 13.0, Act::Result(i));
        s.role = Role::Radio(i == st.selected);
        s.alt = match (&h.act, &h.icon) {
            (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
            (_, IconRef::File(p)) => Act::Open(What::Menu(Menu::File(p.clone()))),
            _ => Act::None,
        };
        let mut r = q.inset(10.0, 0.0);
        ui.picture(&h.icon, r.cut_left(30.0).center(28.0, 28.0));
        r.cut_left(12.0);
        let w = ui.p.measure(h.kind, 11.5, 400) + 4.0;
        ui.right(h.kind, r.cut_right(w), 11.5, 400, c.faint);
        r.cut_right(8.0);
        if h.sub.is_empty() {
            ui.text(&h.title, r, 13.5, 600, c.text);
        } else {
            ui.text(&h.title, rect(r.x, r.y + 5.0, r.w, 20.0), 13.5, 600, c.text);
            ui.text(&h.sub, rect(r.x, r.y + 24.0, r.w, 17.0), 11.5, 400, c.dim);
        }
    }
    let Some(h) = st.results.get(st.selected) else { return };
    ui.card(side);
    side = side.inset(14.0, 16.0);
    let file = matches!(h.icon, IconRef::File(_));
    let pic = side.cut_top(if file { 76.0 } else { 62.0 });
    match &h.icon {
        IconRef::File(p) => ui.picture(&IconRef::File(format!("preview:{p}")), pic.center(110.0, 72.0)),
        i => ui.picture(i, pic.center(58.0, 58.0)),
    }
    side.cut_top(10.0);
    ui.center(&h.title, side.cut_top(24.0), 16.0, 600, c.text);
    ui.center(if h.sub.is_empty() { h.kind } else { &h.sub }, side.cut_top(20.0), 12.0, 400, c.dim);
    side.cut_top(12.0);
    ui.button(side.cut_top(36.0), None, tr("Open"), Kind::Primary, Act::Result(st.selected));
    for (gl, l, act) in &h.more {
        if side.h < LINE {
            break;
        }
        side.cut_top(2.0);
        let mut r = side.cut_top(32.0);
        let bad = *gl == g::DELETE;
        ui.spot(r, l, 10.0, act.clone());
        r.cut_left(10.0);
        ui.p.icon(*gl, r.cut_left(18.0), 14.0, if bad { c.bad } else { c.dim });
        r.cut_left(10.0);
        ui.text(l, r, 13.0, 400, if bad { c.bad } else { c.text });
    }
}

// FORK: Redesigned Windows 11 Start menu helpers, alphabetical grouping, and folder icons.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Win11Entry {
    App(String, String),
    Folder(String),
}
impl Win11Entry {
    fn label(&self) -> &str {
        match self {
            Win11Entry::App(_, name) | Win11Entry::Folder(name) => name,
        }
    }
}

fn fold_key(s: &str) -> String {
    s.chars().flat_map(|c| smooth_core::search::fold(c).to_lowercase()).collect()
}

fn win11_groups(apps: &[smooth_platform::apps::App]) -> Vec<(char, Vec<Win11Entry>)> {
    let mut map: std::collections::BTreeMap<char, Vec<Win11Entry>> = std::collections::BTreeMap::new();
    let mut folders_seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    for a in apps {
        if a.folder.is_empty() {
            let k = smooth_core::search::group_key(&a.name);
            map.entry(k).or_default().push(Win11Entry::App(a.id.clone(), a.name.clone()));
        } else if folders_seen.insert(a.folder.to_lowercase()) {
            let k = smooth_core::search::group_key(&a.folder);
            map.entry(k).or_default().push(Win11Entry::Folder(a.folder.clone()));
        }
    }
    let mut out: Vec<(char, Vec<Win11Entry>)> = map.into_iter().collect();
    out.sort_by_key(|(k, _)| (*k != '#', *k));
    for (_, entries) in &mut out {
        entries.sort_by_key(|e| fold_key(e.label()));
    }
    out
}

fn win11_folder_apps(apps: &[smooth_platform::apps::App], folder: &str) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = apps.iter().filter(|a| a.folder.eq_ignore_ascii_case(folder)).map(|a| (a.id.clone(), a.name.clone())).collect();
    v.sort_by_key(|(_, name)| fold_key(name));
    v
}

fn win11_section_height(count: usize, view: StartAllView) -> f32 {
    if count == 0 {
        return WIN11_ROW_H;
    }
    match view {
        StartAllView::Grid => count.div_ceil(WIN11_COLS) as f32 * WIN11_TILE_H,
        StartAllView::List => count as f32 * WIN11_ROW_H,
    }
}

fn win11_body_height(st: &State) -> f32 {
    let pins = pinned(st).len().div_ceil(WIN11_COLS).max(1) as f32;
    let mut h = WIN11_HEAD_H + pins * WIN11_TILE_H + 14.0;
    let apps = listed(st);
    if apps.is_empty() {
        return h;
    }
    let view = st.cfg.search.start_all_view;
    h += WIN11_ALL_HEAD_H;
    if let Some(folder) = &st.start_folder {
        let items = win11_folder_apps(apps, folder);
        h += WIN11_GROUP_HEAD_H + 8.0 + win11_section_height(items.len(), view);
    } else {
        let groups = win11_groups(apps);
        for (i, (_, entries)) in groups.iter().enumerate() {
            if i > 0 {
                h += WIN11_GROUP_GAP;
            }
            h += WIN11_GROUP_HEAD_H + win11_section_height(entries.len(), view);
        }
    }
    h + 12.0
}

fn folder_icon(ui: &Ui, r: Rect) {
    let w = r.w;
    let h = w * 0.78;
    let top = r.cy() - h / 2.0;
    let back = rect(r.x, top, w * 0.44, h * 0.36);
    let body = rect(r.x, top + h * 0.14, w, h * 0.86);
    ui.p.fill(back, w * 0.08, rgb(0xE0A82E));
    ui.p.fill(body, w * 0.1, rgb(0xF5C84B));
    ui.p.fill(rect(body.x + w * 0.08, body.y + h * 0.08, body.w - w * 0.16, h * 0.08), h * 0.04, rgb(0xFCE08B).alpha(0.7));
}

fn win11_tile_wrapped(ui: &mut Ui, r: Rect, id: &str) {
    let name = ui.st.app_name(id);
    let q = r.inset(4.0, 3.0);
    ui.spot(q, &name, 14.0, Act::Launch(id.into())).alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    let key = ui.st.cfg.bar.icons.get(id).map_or(id, |s| s.as_str());
    ui.picture(&IconRef::App(key.into()), rect(q.cx() - 21.0, q.y + 8.0, 42.0, 42.0));
    let mut style = Ui::style(11.5, 400, ui.c.text, Align::Center);
    style.wrap = true;
    ui.p.text(&name, rect(q.x + 4.0, q.y + 56.0, q.w - 8.0, 34.0), style);
}

fn win11_folder_tile(ui: &mut Ui, r: Rect, folder: &str) {
    let q = r.inset(4.0, 3.0);
    ui.spot(q, folder, 14.0, Act::StartFolder(Some(folder.into())));
    folder_icon(ui, rect(q.cx() - 21.0, q.y + 8.0, 42.0, 42.0));
    let mut style = Ui::style(11.5, 400, ui.c.text, Align::Center);
    style.wrap = true;
    ui.p.text(folder, rect(q.x + 4.0, q.y + 56.0, q.w - 8.0, 34.0), style);
}

fn win11_app_row(ui: &mut Ui, r: Rect, id: &str) {
    let name = ui.st.app_name(id);
    let mut q = r.inset(4.0, 2.0);
    ui.spot(q, &name, 10.0, Act::Launch(id.into())).alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    q.cut_left(8.0);
    let key = ui.st.cfg.bar.icons.get(id).map_or(id, |s| s.as_str());
    ui.picture(&IconRef::App(key.into()), q.cut_left(26.0).center(24.0, 24.0));
    q.cut_left(12.0);
    ui.text(&name, q, 13.0, 400, ui.c.text);
}

fn win11_folder_row(ui: &mut Ui, r: Rect, folder: &str) {
    let mut q = r.inset(4.0, 2.0);
    ui.spot(q, folder, 10.0, Act::StartFolder(Some(folder.into())));
    q.cut_left(8.0);
    folder_icon(ui, q.cut_left(26.0).center(24.0, 24.0));
    q.cut_left(12.0);
    ui.p.icon(g::RIGHT, q.cut_right(22.0), 11.0, ui.c.faint);
    ui.text(folder, q, 13.0, 400, ui.c.text);
}

fn win11_body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    ui.text(tr("Pinned"), a.cut_top(WIN11_HEAD_H).inset(12.0, 0.0), 14.0, 600, c.text);
    let pins = pinned(st);
    if pins.is_empty() {
        ui.text(tr("Right-click an app to pin it here"), a.cut_top(WIN11_TILE_H).inset(12.0, 0.0), 13.0, 400, c.faint);
    }
    for row in pins.chunks(WIN11_COLS) {
        for (id, r) in row.iter().zip(a.cut_top(WIN11_TILE_H).columns(WIN11_COLS, 0.0)) {
            win11_tile_wrapped(ui, r, id);
        }
    }
    let apps = listed(st);
    if apps.is_empty() {
        return;
    }
    a.cut_top(14.0);
    let mut head = a.cut_top(WIN11_ALL_HEAD_H);
    let view = st.cfg.search.start_all_view;
    let view_label = match view {
        StartAllView::Grid => tr("View: Grid"),
        StartAllView::List => tr("View: List"),
    };
    let vw = ui.p.measure(view_label, 12.5, 400) + 34.0;
    let vr = head.cut_right(vw).center(vw, 30.0);
    ui.spot(vr, view_label, 8.0, Act::Open(What::Menu(Menu::StartView)));
    let mut vq = vr.inset(8.0, 0.0);
    ui.p.icon(g::DOWN, vq.cut_right(14.0), 10.0, c.dim);
    ui.text(view_label, vq, 12.5, 400, c.text);
    ui.text(tr("All"), head.inset(12.0, 0.0), 14.0, 600, c.text);

    if let Some(folder) = &st.start_folder {
        let mut back = a.cut_top(WIN11_GROUP_HEAD_H);
        ui.icon_button(back.cut_left(30.0).center(28.0, 28.0), g::BACK, tr("Back"), Act::StartFolder(None));
        back.cut_left(4.0);
        folder_icon(ui, back.cut_left(22.0).center(20.0, 20.0));
        back.cut_left(8.0);
        ui.text(folder, back, 14.0, 600, c.text);
        a.cut_top(8.0);
        let items = win11_folder_apps(apps, folder);
        if items.is_empty() {
            ui.text(tr("Empty folder"), a.cut_top(WIN11_ROW_H).inset(12.0, 0.0), 13.0, 400, c.faint);
        } else if view == StartAllView::Grid {
            for row in items.chunks(WIN11_COLS) {
                for ((id, _), r) in row.iter().zip(a.cut_top(WIN11_TILE_H).columns(WIN11_COLS, 0.0)) {
                    win11_tile_wrapped(ui, r, id);
                }
            }
        } else {
            for (id, _) in &items {
                win11_app_row(ui, a.cut_top(WIN11_ROW_H), id);
            }
        }
        return;
    }

    for (i, (letter, entries)) in win11_groups(apps).into_iter().enumerate() {
        if i > 0 {
            a.cut_top(WIN11_GROUP_GAP);
        }
        ui.text(&letter.to_string(), a.cut_top(WIN11_GROUP_HEAD_H).inset(12.0, 0.0), 14.0, 600, c.text);
        match view {
            StartAllView::Grid => {
                for row in entries.chunks(WIN11_COLS) {
                    for (entry, r) in row.iter().zip(a.cut_top(WIN11_TILE_H).columns(WIN11_COLS, 0.0)) {
                        match entry {
                            Win11Entry::App(id, _) => win11_tile_wrapped(ui, r, id),
                            Win11Entry::Folder(name) => win11_folder_tile(ui, r, name),
                        }
                    }
                }
            }
            StartAllView::List => {
                for entry in &entries {
                    let r = a.cut_top(WIN11_ROW_H);
                    match entry {
                        Win11Entry::App(id, _) => win11_app_row(ui, r, id),
                        Win11Entry::Folder(name) => win11_folder_row(ui, r, name),
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // FORK: Verify alphabetical bucketing, '#' ordering, and subfolder deduplication in Win11 Start menu.
    #[test]
    fn win11_groups_bucket_letters_and_collapse_subfolders() {
        let app = |id: &str, name: &str, folder: &str| smooth_platform::apps::App { id: id.into(), name: name.into(), folder: folder.into(), ..Default::default() };
        let apps = vec![
            app("calc", "Calculator", ""),
            app("7zfm", "7-Zip File Manager", "7-Zip"),
            app("7zhelp", "7-Zip Help", "7-Zip"),
            app("yt", "YouTube", "Chrome Apps"),
            app("fb", "Facebook", "Chrome Apps"),
            app("ag", "Antigravity", ""),
            app("acc", "Magnifier", "Accessibility"),
        ];
        let groups = win11_groups(&apps);
        assert_eq!(groups.iter().map(|(k, _)| *k).collect::<Vec<_>>(), vec!['#', 'A', 'C']);
        assert_eq!(groups[0].1, vec![Win11Entry::Folder("7-Zip".into())]);
        assert_eq!(groups[1].1, vec![Win11Entry::Folder("Accessibility".into()), Win11Entry::App("ag".into(), "Antigravity".into())]);
        assert_eq!(groups[2].1, vec![Win11Entry::App("calc".into(), "Calculator".into()), Win11Entry::Folder("Chrome Apps".into())]);
        assert_eq!(win11_folder_apps(&apps, "Chrome Apps").len(), 2);
    }
}
