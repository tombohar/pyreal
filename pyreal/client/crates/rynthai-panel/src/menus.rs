//! The panel's popups, as RynthAi's draws them: the options menu (opacity, size, the features'
//! shortcuts, what the panel shows), the character windows, a tab's side menu, a Loaded files
//! row's list and file menu, and My settings' pin list.
//!
//! Each is a box in the panel's colours with RynthAi's menu rows; a row the host has nothing
//! behind is greyed and says so.

use pyreal_ui_kit::draw::Rect;
use pyreal_ui_kit::widgets;

use crate::dash::{show, slot};
use crate::drawers::{self, NOT_YET};
use crate::glyphs::Glyph;
use crate::icons::Canvas;
use crate::interface::{
    Drawer, FileKind, Output, Popup, Request, Setting, Side, State, View, Window,
};
use crate::theme::Theme;
use crate::ui::{Face, Ui};

const PAD: f32 = 5.0;
const ITEM_H: f32 = 24.0;

/// Pop-out's tooltip line: the window opens docked until the client can pop windows out.
pub const NOT_YET_POP_OUT: &str =
    "Not in Pyreal yet: windows open docked in the game's window; popping out comes later.";

/// What a menu row does.
#[derive(Debug, Clone)]
enum Act {
    Ask(Request),
    Prefs(fn(&mut State)),
    Drawer(Drawer),
    /// Nothing behind it here.
    None,
}

/// A menu row.
struct Item {
    icon: Glyph,
    label: String,
    hint: String,
    tip: String,
    act: Act,
}

impl Item {
    fn new(icon: Glyph, label: &str, hint: &str, tip: &str, act: Act) -> Self {
        Self {
            icon,
            label: label.to_owned(),
            hint: hint.to_owned(),
            tip: tip.to_owned(),
            act,
        }
    }
}

/// The open popup, over the panel and its drawers.
pub fn frame(ui: &mut Ui<'_, '_, '_>, view: &View, state: &mut State, out: &mut Output) {
    // The presses held back from what lies under the popup are the popup's.
    if let Some(m) = state.masked.take() {
        ui.ctx.input.pressed = m.pressed;
        ui.ctx.input.mouse = m.mouse;
        ui.ctx.input.wheel = m.wheel;
    }
    if !matches!(state.popup, Some((Popup::Pick(_), _))) {
        state.pick_for = None;
    }
    let Some((popup, at)) = state.popup else {
        state.popup_rect = None;
        return;
    };
    // A press outside the popup closes it (one that opened another leaves that one open).
    if state.popup_close.take() == Some(popup) {
        state.popup = None;
        state.popup_rect = None;
        return;
    }
    // Open, it is over every tooltip of what lies outside it: only its own show.
    ui.clear_tip();
    let rect = match popup {
        Popup::Options => options(ui, view, state, out, at),
        Popup::Char => list(ui, state, out, at, 200.0, &char_items(view)),
        Popup::Side(d) => {
            let right = drawers::side_of(state, d) == Side::Right;
            let items = [Item::new(
                if right {
                    Glyph::ArrowLeft
                } else {
                    Glyph::ArrowRight
                },
                if right {
                    "Move to the left edge"
                } else {
                    "Move to the right edge"
                },
                "",
                "This drawer's tab goes to the dashboard's other edge.",
                Act::Drawer(d),
            )];
            list(ui, state, out, at, 170.0, &items)
        }
        Popup::Pick(kind) => pick(ui, view, state, out, at, kind),
        Popup::Files(kind) => list(ui, state, out, at, 190.0, &file_items(view, kind)),
        Popup::Pins => pins(ui, state, out, at),
    };
    ui.ctx.input.popup(rect);
    state.popup_rect = Some(rect);
}

/// Where a box `w` by `h` hangs from `at`, kept inside the screen.
fn place(ui: &Ui<'_, '_, '_>, at: (f32, f32), w: f32, h: f32) -> (f32, f32) {
    let screen = ui.p.screen;
    let x = at.0.min(screen.0 - w).max(0.0).round();
    let y = at.1.min(screen.1 - h).max(0.0).round();
    (x, y)
}

/// The box's ground and frame. Under the drawn ground, a flat fill in the ground's colour (all
/// but the rounded corners) hides what lies under the popup, which the drawn ground's slight
/// see-through lets show.
fn ground(ui: &mut Ui<'_, '_, '_>, c: &mut Canvas, r: Rect) {
    let t = ui.t;
    let round = ui.px(4.0).ceil();
    let solid = t.bg | 0xFF00_0000;
    ui.p.fill(
        Rect::new(r.x + round, r.y + 1.0, r.w - 2.0 * round, r.h - 2.0),
        solid,
    );
    ui.p.fill(
        Rect::new(r.x + 1.0, r.y + round, r.w - 2.0, r.h - 2.0 * round),
        solid,
    );
    c.add_rect_filled(
        (r.x, r.y),
        (r.right(), r.bottom()),
        Theme::a(t.bg, 0.98),
        ui.px(4.0),
    );
    c.add_rect((r.x, r.y), (r.right(), r.bottom()), t.line, ui.px(4.0), 1.0);
}

/// A menu row at `y`: true when chosen.
fn item_row(ui: &mut Ui<'_, '_, '_>, c: &mut Canvas, it: &Item, x: f32, y: f32, w: f32) -> bool {
    let t = ui.t;
    let h = ui.px(ITEM_H);
    let r = Rect::new(x, y, w, h);
    let usable = !matches!(it.act, Act::None);
    let hit = ui.hit(&format!("menu {}", it.label), r, usable);
    if hit.over {
        if usable {
            if !it.tip.is_empty() {
                ui.tip_text(&it.tip);
            }
        } else {
            let mut lines: Vec<&str> = it.tip.split('\n').collect();
            let head = lines.remove(0);
            lines.push(NOT_YET);
            ui.tip(if head.is_empty() { &it.label } else { head }, &lines);
        }
    }
    if hit.over && usable {
        c.add_rect_filled((x, y), (x + w, y + h), t.key, ui.px(3.0));
    }
    let fg = if usable {
        if hit.over {
            t.text
        } else {
            t.dim
        }
    } else {
        t.faint
    };
    ui.glyph(c, it.icon, (x + ui.px(6.0), y), (ui.px(14.0), h), 13.0, fg);
    let lf = ui.style(Face::Narrow11, if usable { t.text } else { t.faint }, 0.0);
    ui.text(lf, x + ui.px(26.0), y, h, &it.label);
    if !it.hint.is_empty() {
        let hf = ui.style(Face::Dash9, t.faint, 0.0);
        let hw = ui.measure(&hf, &it.hint);
        ui.text(hf, x + w - ui.px(8.0) - hw, y, h, &it.hint);
    }
    hit.click && usable
}

fn separator(ui: &Ui<'_, '_, '_>, c: &mut Canvas, x: f32, y: f32, w: f32) -> f32 {
    let ly = (y + ui.px(4.0)).round() + 0.5;
    c.add_line(
        (x + ui.px(4.0), ly),
        (x + w - ui.px(4.0), ly),
        ui.t.line,
        1.0,
    );
    y + ui.px(9.0)
}

fn act(state: &mut State, out: &mut Output, a: Act) {
    match a {
        Act::Ask(r) => out.requests.push(r),
        Act::Prefs(f) => {
            f(state);
            out.prefs_changed = true;
        }
        Act::Drawer(d) => {
            if state
                .popup
                .is_some_and(|(p, _)| matches!(p, Popup::Side(_)))
            {
                drawers::move_side(state, d, out);
            } else {
                drawers::toggle(state, d, out);
            }
        }
        Act::None => {}
    }
}

/// A plain menu of `items`, `w` RynthAi pixels wide.
fn list(
    ui: &mut Ui<'_, '_, '_>,
    state: &mut State,
    out: &mut Output,
    at: (f32, f32),
    w: f32,
    items: &[Item],
) -> Rect {
    let w = ui.px(w);
    let pad = ui.px(PAD);
    let n = f32::from(u16::try_from(items.len()).unwrap_or(u16::MAX));
    let h = 2.0 * pad + n * ui.px(ITEM_H);
    let (x, y) = place(ui, at, w, h);
    let r = Rect::new(x, y, w, h);
    let mut g = Canvas::new();
    ground(ui, &mut g, r);
    show(ui, state, slot::POPUP, &g.ops, r);
    let mut c = Canvas::new();
    let mut iy = y + pad;
    let mut chosen = None;
    for it in items {
        if item_row(ui, &mut c, it, x + pad, iy, w - 2.0 * pad) {
            chosen = Some(it.act.clone());
        }
        iy += ui.px(ITEM_H);
    }
    show(ui, state, slot::POPUP_ART, &c.ops, r);
    ui.flush_text();
    if let Some(a) = chosen {
        act(state, out, a);
        state.popup = None;
    }
    r
}

// ── Options ───────────────────────────────────────────────────────────

fn options_items(view: &View, state: &State) -> (Vec<Item>, Vec<Item>) {
    let has = |w| view.has(w);
    let open_or_none = |w: Window| {
        if has(w) {
            Act::Ask(Request::Toggle(w))
        } else {
            Act::None
        }
    };
    let main = vec![
        Item::new(
            Glyph::Magnifier,
            "Find a feature",
            "/ra find",
            "Find a feature: search every setting and window by name.",
            Act::None,
        ),
        Item::new(
            Glyph::Code,
            "Classic look",
            "",
            "The Classic look: RynthAi's tabbed window.",
            Act::None,
        ),
        Item::new(
            Glyph::ArrowSquareOut,
            "Pop out",
            "",
            &format!("Pop the dashboard out into a window of its own.\n{NOT_YET_POP_OUT}"),
            Act::None,
        ),
        Item::new(
            Glyph::Info,
            "Why is it doing that?",
            "/ra why",
            "Says in chat what the bot is doing and why.",
            Act::Ask(Request::Why),
        ),
        Item::new(
            Glyph::Crosshair,
            "Fight the monster I select",
            "OFF",
            "Combat fights the monster you select first.",
            Act::None,
        ),
        Item::new(
            Glyph::Flask,
            "Debuff every monster first",
            "OFF",
            "Combat debuffs each monster before attacking it.",
            Act::None,
        ),
        Item::new(
            Glyph::Battery,
            "No recharge for now",
            "",
            "Stop recharging mana and stamina for a while.",
            Act::None,
        ),
        Item::new(
            Glyph::Knife,
            "Active gear",
            "",
            "The weapons and wands Combat uses.",
            Act::None,
        ),
        Item::new(
            Glyph::MapTrifold,
            "ACMAPS maps",
            "",
            "Your own ACMAPS maps of dungeons.",
            Act::None,
        ),
        Item::new(
            Glyph::Hourglass,
            "Timed commands",
            "",
            "Commands said on a timer.",
            Act::None,
        ),
        Item::new(
            Glyph::SquaresFour,
            "Command buttons",
            "",
            "Buttons that say a command.",
            open_or_none(Window::CommandButtons),
        ),
        Item::new(
            Glyph::Coins,
            "Trade shop",
            "",
            "Sell from a shop of your own.",
            open_or_none(Window::TradeShop),
        ),
        Item::new(
            Glyph::Sword,
            "Dirty Fighting heights",
            "",
            "The attack heights Dirty Fighting uses.",
            Act::None,
        ),
        Item::new(
            Glyph::X,
            "Clear busy",
            "",
            "Clear the client's busy state when it sticks.",
            Act::None,
        ),
        Item::new(
            Glyph::Warning,
            "Report a Problem or Feature",
            "",
            "Tell the staff what went wrong, or an idea.",
            open_or_none(Window::ReportProblem),
        ),
    ];
    let on = |b: bool| if b { "ON" } else { "OFF" };
    let shows = vec![
        Item::new(
            Glyph::Info,
            "Show bot activity",
            on(state.prefs.show_activity),
            "The line under the header: what the bot does now.",
            Act::Prefs(|s| s.prefs.show_activity = !s.prefs.show_activity),
        ),
        Item::new(
            Glyph::Hourglass,
            "Show FPS and timers",
            on(state.prefs.show_footer),
            "The footer: frame rate, version and uptimes.",
            Act::Prefs(|s| s.prefs.show_footer = !s.prefs.show_footer),
        ),
        Item::new(
            Glyph::Warning,
            "Show Report button",
            on(state.prefs.show_report),
            "The Report a Problem key at the foot.",
            Act::Prefs(|s| s.prefs.show_report = !s.prefs.show_report),
        ),
    ];
    (main, shows)
}

fn options(
    ui: &mut Ui<'_, '_, '_>,
    view: &View,
    state: &mut State,
    out: &mut Output,
    at: (f32, f32),
) -> Rect {
    let t = ui.t;
    let w = ui.px(232.0);
    let pad = ui.px(PAD);
    let (main, shows) = options_items(view, state);
    let step_h = ui.px(24.0);
    let n = f32::from(u16::try_from(main.len() + shows.len()).unwrap_or(u16::MAX));
    let h = 2.0 * pad + 2.0 * step_h + 2.0 * ui.px(9.0) + n * ui.px(ITEM_H);
    // Hung from the ⋯ button's right edge.
    let (x, y) = place(ui, (at.0 - w, at.1), w, h);
    let r = Rect::new(x, y, w, h);
    let mut g = Canvas::new();
    ground(ui, &mut g, r);
    show(ui, state, slot::POPUP, &g.ops, r);
    let mut c = Canvas::new();
    let (ix, iw) = (x + pad, w - 2.0 * pad);
    let mut iy = y + pad;

    // OPACITY and SIZE, each stepped.
    let opacity = pyreal_primitives::num::to_i32(state.prefs.opacity * 100.0);
    if let Some(v) = step_row(
        ui,
        &mut c,
        "OPACITY",
        &format!("{opacity}%"),
        opacity,
        (10, 100),
        10,
        ix,
        iy,
        iw,
    ) {
        #[allow(clippy::cast_precision_loss)]
        // LINT-OK: 10 to 100.
        let o = v as f32 / 100.0;
        state.prefs.opacity = o;
        out.prefs_changed = true;
    }
    iy += step_h;
    let size = i32::try_from(state.prefs.size).unwrap_or(100);
    if let Some(v) = step_row(
        ui,
        &mut c,
        "SIZE",
        &format!("{size}%"),
        size,
        (50, 200),
        10,
        ix,
        iy,
        iw,
    ) {
        state.prefs.size = u32::try_from(v).unwrap_or(100);
        out.prefs_changed = true;
    }
    iy += step_h;
    iy = separator(ui, &mut c, ix, iy, iw);
    let mut chosen = None;
    for it in &main {
        if item_row(ui, &mut c, it, ix, iy, iw) {
            chosen = Some(it.act.clone());
        }
        iy += ui.px(ITEM_H);
    }
    iy = separator(ui, &mut c, ix, iy, iw);
    for it in &shows {
        if item_row(ui, &mut c, it, ix, iy, iw) {
            chosen = Some(it.act.clone());
        }
        iy += ui.px(ITEM_H);
    }
    let _ = t;
    show(ui, state, slot::POPUP_ART, &c.ops, r);
    ui.flush_text();
    if let Some(a) = chosen {
        // The show switches leave the menu open, as RynthAi's do.
        let stays = matches!(a, Act::Prefs(_));
        act(state, out, a);
        if !stays {
            state.popup = None;
        }
    }
    r
}

/// A stepped row: its label, − value +. The new value when stepped.
#[allow(clippy::too_many_arguments)]
fn step_row(
    ui: &mut Ui<'_, '_, '_>,
    c: &mut Canvas,
    label: &str,
    value: &str,
    v: i32,
    (lo, hi): (i32, i32),
    step: i32,
    x: f32,
    y: f32,
    w: f32,
) -> Option<i32> {
    let t = ui.t;
    let h = ui.px(24.0);
    let lf = ui.style(Face::Narrow9, t.faint, 0.16);
    ui.text(lf, x + ui.px(6.0), y, h, label);
    let s = ui.px(18.0);
    let vw = ui.px(40.0);
    let plus = Rect::new(x + w - ui.px(4.0) - s, y + (h - s) * 0.5, s, s);
    let minus = Rect::new(plus.x - vw - s, plus.y, s, s);
    let mut got = None;
    for (r, g, d, name) in [
        (minus, Glyph::Minus, -step, "less"),
        (plus, Glyph::Plus, step, "more"),
    ] {
        let can = (v + d).clamp(lo, hi) != v;
        let hit = ui.hit(&format!("{label} {name}"), r, can);
        c.add_rect_filled((r.x, r.y), (r.right(), r.bottom()), t.key, ui.px(3.0));
        c.add_rect((r.x, r.y), (r.right(), r.bottom()), t.line, ui.px(3.0), 1.0);
        let fg = if !can {
            t.faint
        } else if hit.over {
            t.text
        } else {
            t.dim
        };
        ui.glyph(c, g, (r.x, r.y), (r.w, r.h), 10.0, fg);
        if hit.click {
            got = Some((v + d).clamp(lo, hi));
        }
    }
    let vf = ui.style(Face::Dash10, t.text, 0.0);
    let tw = ui.measure(&vf, value);
    ui.text(vf, minus.right() + (vw - tw) * 0.5, y, h, value);
    got
}

// ── Character windows ─────────────────────────────────────────────────

fn char_items(view: &View) -> Vec<Item> {
    let win = |icon, label: &str, w: Window| {
        let act = if view.has(w) {
            Act::Ask(Request::Toggle(w))
        } else {
            Act::None
        };
        Item::new(
            icon,
            label,
            if view.is_open(w) { "OPEN" } else { "" },
            "",
            act,
        )
    };
    vec![
        win(Glyph::User, "Character", Window::Character),
        Item::new(
            Glyph::SquaresFour,
            "Mini Remote",
            "",
            "The Mini Remote drawer.",
            Act::Drawer(Drawer::Remote),
        ),
        win(Glyph::Sparkle, "Spells", Window::Spells),
        win(Glyph::Scroll, "Quests", Window::Quests),
        Item::new(
            Glyph::Hourglass,
            "Quest Timers",
            "",
            "When each quest can be done again.",
            Act::None,
        ),
        Item::new(
            Glyph::Heart,
            "Pets",
            "",
            "Your pets and summons.",
            Act::None,
        ),
        Item::new(
            Glyph::Flask,
            "Crafting",
            "",
            "Recipes and what you can make.",
            Act::None,
        ),
        win(Glyph::User, "Fellowship", Window::Fellowship),
        win(Glyph::Star, "Skills", Window::Skills),
        win(Glyph::Backpack, "Inventory", Window::Inventory),
        win(Glyph::SortAscending, "Item Count", Window::ItemCounts),
        Item::new(
            Glyph::Globe,
            "Global Inventory",
            "",
            "Every character's items.",
            Act::None,
        ),
        win(Glyph::User, "Characters", Window::Characters),
    ]
}

// ── Loaded files ──────────────────────────────────────────────────────

fn file_items(view: &View, kind: FileKind) -> Vec<Item> {
    let row = view.file(kind).cloned().unwrap_or_default();
    let mut items = vec![
        Item::new(Glyph::Files, "Save", "", "Save this file.", Act::None),
        Item::new(
            Glyph::Files,
            "Save As",
            "",
            "Save it under another name.",
            Act::None,
        ),
        Item::new(Glyph::Plus, "New", "", "Start a new file.", Act::None),
        Item::new(Glyph::Code, "Rename", "", "Rename this file.", Act::None),
        Item::new(
            Glyph::X,
            "Move to Deleted",
            "",
            "Move this file to the Deleted folder.",
            Act::None,
        ),
    ];
    items.push(Item::new(
        Glyph::ArrowSquareOut,
        "Open folder",
        "",
        "Open the folder these files are in.",
        if row.folder {
            Act::Ask(Request::OpenFolder(kind))
        } else {
            Act::None
        },
    ));
    items.push(Item::new(
        Glyph::ArrowsClockwise,
        "Reload",
        "",
        "Read the files again from the folder.",
        if row.reload {
            Act::Ask(Request::Reload(kind))
        } else {
            Act::None
        },
    ));
    items
}

/// The search box's focus id in the kit's terms.
const PICK_SEARCH: u32 = 0x5259_4e02;

/// The rows a file list shows for the search `words`, as `(index in items, name)`: those whose
/// name holds the words, whatever their case, in alphabetical order with any "(none)" first.
#[must_use]
pub fn pick_rows<'a>(items: &'a [String], words: &str) -> Vec<(usize, &'a str)> {
    let words = words.trim().to_lowercase();
    let mut rows: Vec<(usize, &str)> = items
        .iter()
        .enumerate()
        .filter(|(_, n)| words.is_empty() || n.to_lowercase().contains(&words))
        .map(|(i, n)| (i, n.as_str()))
        .collect();
    rows.sort_by(|a, b| {
        let none = |n: &str| !n.trim().eq_ignore_ascii_case("(none)");
        (none(a.1), a.1.to_lowercase(), a.0).cmp(&(none(b.1), b.1.to_lowercase(), b.0))
    });
    rows
}

/// A file list: a search box on top, focused as it opens, and the files under it in
/// alphabetical order, cut to what holds the words typed. Enter picks the first, Escape closes
/// it, and a long list scrolls.
fn pick(
    ui: &mut Ui<'_, '_, '_>,
    view: &View,
    state: &mut State,
    out: &mut Output,
    at: (f32, f32),
    kind: FileKind,
) -> Rect {
    let t = ui.t;
    if state.pick_for != Some(kind) {
        state.pick_for = Some(kind);
        state.pick_search.clear();
        state.pick_focus = PICK_SEARCH;
        state.popup_scroll = 0.0;
    }
    // Escape closes the list, from its box or not.
    if ui.ctx.input.take_key(pyreal_ui_kit::input::vk::ESCAPE) {
        state.popup = None;
        state.pick_for = None;
        state.pick_focus = 0;
        return Rect::new(at.0, at.1, 0.0, 0.0);
    }
    let row = view.file(kind).cloned().unwrap_or_default();
    let w = ui.px(200.0);
    let pad = ui.px(PAD);
    let ih = ui.px(22.0);
    let sh = ui.px(22.0);
    // Its height is the whole list's, so it does not jump as the words cut it.
    let shown = row.items.len().clamp(1, 12);
    let n = f32::from(u16::try_from(shown).unwrap_or(12));
    let h = 3.0 * pad + sh + n * ih;
    let (x, y) = place(ui, at, w, h);
    let r = Rect::new(x, y, w, h);
    let mut g = Canvas::new();
    ground(ui, &mut g, r);
    show(ui, state, slot::POPUP, &g.ops, r);
    let search = Rect::new(x + pad, y + pad, w - 2.0 * pad, sh);
    let entered = widgets::text_box(
        ui.p,
        ui.ctx,
        search,
        &mut state.pick_search,
        &mut state.pick_focus,
        PICK_SEARCH,
    );
    ui.note("pick search", search);
    if state.pick_search.is_empty() && state.pick_focus != PICK_SEARCH {
        let f = ui.style(Face::Narrow11, t.faint, 0.0);
        ui.text(f, search.x + ui.px(7.0), search.y, sh, "Search");
    }
    let rows = pick_rows(&row.items, &state.pick_search);
    let area = Rect::new(
        x + pad,
        search.bottom() + pad,
        w - 2.0 * pad,
        h - 3.0 * pad - sh,
    );
    let content = f32::from(u16::try_from(rows.len()).unwrap_or(u16::MAX)) * ih;
    let off = widgets::scroll(ui.p, ui.ctx, area, content, &mut state.popup_scroll);
    let mut c = Canvas::new();
    ui.p.list.push_clip(area);
    let mut chosen = None;
    if rows.is_empty() {
        let f = ui.style(Face::Narrow11, t.faint, 0.0);
        let words = if row.items.is_empty() {
            "No files."
        } else {
            "No file holds those words."
        };
        ui.text(f, area.x + ui.px(6.0), area.y, ih, words);
    }
    for (place_in, (i, name)) in rows.iter().enumerate() {
        let iy = area.y - off + f32::from(u16::try_from(place_in).unwrap_or(u16::MAX)) * ih;
        if iy + ih < area.y || iy > area.bottom() {
            continue;
        }
        let ir = Rect::new(area.x, iy, area.w - ui.px(8.0), ih);
        let hit = ui.hit(&format!("pick {name}"), ir, true);
        let lit = row.chosen == Some(*i);
        if hit.over || lit {
            c.add_rect_filled((ir.x, ir.y), (ir.right(), ir.bottom()), t.key, ui.px(3.0));
        }
        let f = ui.style(Face::Narrow11, if lit { t.accent } else { t.text }, 0.0);
        ui.text_clipped(f, ir.x + ui.px(6.0), iy, ih, name, area);
        if hit.click {
            chosen = Some(*i);
        }
    }
    if entered && !state.pick_search.trim().is_empty() {
        chosen = chosen.or_else(|| rows.first().map(|(i, _)| *i));
    }
    show(ui, state, slot::POPUP_ART, &c.ops, r);
    ui.flush_text();
    ui.p.list.pop_clip();
    if let Some(i) = chosen {
        out.requests.push(Request::Choose(kind, i));
        state.popup = None;
        state.pick_for = None;
        state.pick_focus = 0;
        state.popup_scroll = 0.0;
    }
    r
}

// ── My settings' pins ─────────────────────────────────────────────────

const ALL_SETTINGS: [Setting; 12] = [
    Setting::MonsterRange,
    Setting::NavReach,
    Setting::RingRange,
    Setting::ApproachRange,
    Setting::Blast,
    Setting::CorpseRange,
    Setting::Coverage,
    Setting::SightDistance,
    Setting::SkipDeadEnds,
    Setting::AvoidHazards,
    Setting::DistanceFromWalls,
    Setting::WalkIntoRooms,
];

fn pins(ui: &mut Ui<'_, '_, '_>, state: &mut State, out: &mut Output, at: (f32, f32)) -> Rect {
    let t = ui.t;
    let w = ui.px(240.0);
    let pad = ui.px(PAD);
    let ih = ui.px(22.0);
    let words = state.search.to_lowercase();
    let shown: Vec<Setting> = ALL_SETTINGS
        .into_iter()
        .filter(|s| words.is_empty() || drawers::spec(*s).0.to_lowercase().contains(&words))
        .collect();
    let n = f32::from(u16::try_from(shown.len().max(1)).unwrap_or(12));
    let h = 2.0 * pad + ui.px(26.0) + n * ih;
    let (x, y) = place(ui, (at.0 - w, at.1), w, h);
    let r = Rect::new(x, y, w, h);
    let mut g = Canvas::new();
    ground(ui, &mut g, r);
    show(ui, state, slot::POPUP, &g.ops, r);
    let search = Rect::new(x + pad, y + pad, w - 2.0 * pad, ui.px(22.0));
    widgets::text_box(
        ui.p,
        ui.ctx,
        search,
        &mut state.search,
        &mut state.search_focus,
        0x5259_4e01,
    );
    ui.note("pin search", search);
    let mut c = Canvas::new();
    let mut iy = y + pad + ui.px(26.0);
    let mut toggled = None;
    for s in shown {
        let label = drawers::spec(s).0;
        let ir = Rect::new(x + pad, iy, w - 2.0 * pad, ih);
        let hit = ui.hit(&format!("pin {label}"), ir, true);
        let pinned = state.prefs.pinned.contains(&s);
        if hit.over {
            c.add_rect_filled((ir.x, ir.y), (ir.right(), ir.bottom()), t.key, ui.px(3.0));
            ui.tip_text(if pinned {
                "Pinned to My settings. Click to unpin it."
            } else {
                "Click to pin it to My settings."
            });
        }
        ui.glyph(
            &mut c,
            Glyph::Pin,
            (ir.x + ui.px(4.0), iy),
            (ui.px(14.0), ih),
            12.0,
            if pinned { t.accent } else { t.faint },
        );
        let f = ui.style(Face::Narrow11, if pinned { t.text } else { t.dim }, 0.0);
        ui.text(f, ir.x + ui.px(24.0), iy, ih, label);
        if hit.click {
            toggled = Some(s);
        }
        iy += ih;
    }
    show(ui, state, slot::POPUP_ART, &c.ops, r);
    ui.flush_text();
    if let Some(s) = toggled {
        if let Some(i) = state.prefs.pinned.iter().position(|p| *p == s) {
            state.prefs.pinned.remove(i);
        } else {
            state.prefs.pinned.push(s);
        }
        out.prefs_changed = true;
    }
    r
}

#[cfg(test)]
mod tests {
    use super::pick_rows;

    fn names(items: &[String], words: &str) -> Vec<String> {
        pick_rows(items, words)
            .into_iter()
            .map(|(_, n)| n.to_owned())
            .collect()
    }

    /// The files are listed alphabetically whatever their case, "(none)" first, each with its
    /// place in the host's list.
    #[test]
    fn a_file_list_is_alphabetical_with_none_first() {
        let items: Vec<String> = ["Zebra", "(none)", "apple", "Mango", "banana"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        assert_eq!(
            names(&items, ""),
            ["(none)", "apple", "banana", "Mango", "Zebra"]
        );
        assert_eq!(pick_rows(&items, "")[1], (2, "apple"));
    }

    /// The words cut the list to the names that hold them, whatever the case.
    #[test]
    fn the_search_words_cut_the_list() {
        let items: Vec<String> = ["Zebra loop", "alpha run", "Mid route", "(none)"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        assert_eq!(names(&items, "RO"), ["Mid route"]);
        assert_eq!(names(&items, " l "), ["alpha run", "Zebra loop"]);
        assert!(names(&items, "xyz").is_empty());
    }
}
