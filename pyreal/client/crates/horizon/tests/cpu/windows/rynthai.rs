//! The RynthAi window: it opens from its name, draws RynthAi's dashboard with every section, its
//! keys switch the Automation window's features, its launchers open Pyreal's windows, its drawers
//! slide out and widen the window, its options menu opens, and what Pyreal has nothing behind is
//! greyed and asks for nothing. An instrument draws it, drawers open, beside Pyreal's own windows
//! in two colour schemes, into PNG files for a person to look at.

use std::sync::Arc;

use pyreal_horizon::art::Art;
use pyreal_horizon::draw::{DrawList, Rect};
use pyreal_horizon::options::HorizonOptions;
use pyreal_horizon::ui::game::GameState;
use pyreal_horizon::ui::input::InputFrame;
use pyreal_horizon::ui::panels::automation::{AutomationRequest, FeatureView, RunState};
use pyreal_horizon::ui::panels::WindowId;
use pyreal_horizon::ui::scheme::ColourScheme;
use pyreal_horizon::ui::HorizonUi;
use pyreal_plugin_api::BotFeature;

use super::automation::in_world;
use crate::Harness;

fn harness(scheme: ColourScheme) -> Harness {
    harness_and_art(scheme).0
}

/// The interface in `scheme` with the client's own pieces, and the art it draws with.
fn harness_and_art(scheme: ColourScheme) -> (Harness, Arc<Art>) {
    let pieces = pyreal_horizon::pieces::Pieces::built_in();
    let art = Arc::new(Art::new(Arc::new(pieces)).with_scheme(scheme.scheme()));
    let options = HorizonOptions {
        colour_scheme: scheme,
        ..HorizonOptions::default()
    };
    let h = Harness {
        ui: HorizonUi::new(Arc::clone(&art), options),
        list: DrawList::default(),
        input: InputFrame::default(),
        screen: (1920.0, 1080.0),
    };
    (h, art)
}

/// A run with Combat, Auto-Buff and Auto-Loot on, Combat fighting.
fn running(h: &mut Harness) {
    let v = &mut h.ui.windows.automation.view;
    v.run = RunState::Running;
    v.run_line = "Fighting a Drudge Skulker.".into();
    for f in [BotFeature::Combat, BotFeature::SelfBuff, BotFeature::Loot] {
        v.features.insert(
            f,
            FeatureView {
                on: true,
                ..FeatureView::default()
            },
        );
    }
    if let Some(c) = v.features.get_mut(&BotFeature::Combat) {
        c.doing = Some("Fighting a Drudge Skulker.".into());
    }
}

fn open(h: &mut Harness, state: &GameState) {
    h.frame(state);
    h.ui.windows.open_by_name("rynthai");
    for _ in 0..30 {
        h.frame(state);
    }
}

fn control(h: &Harness, name: &str) -> Rect {
    h.ui.windows
        .rynthai
        .state
        .controls
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, r)| *r)
        .unwrap_or_else(|| panic!("no control {name}"))
}

fn click(h: &mut Harness, state: &GameState, r: Rect) {
    h.move_to(r.x + r.w / 2.0, r.y + r.h / 2.0);
    h.frame(state);
    h.press();
    h.frame(state);
    h.release();
    h.frame(state);
}

#[test]
fn the_window_opens_by_its_name_with_every_section_of_the_dashboard() {
    let state = in_world();
    let mut h = harness(ColourScheme::Horizon);
    running(&mut h);
    open(&mut h, &state);
    assert!(h.ui.windows.is_open(WindowId::RynthAi));
    let texts = &h.ui.windows.rynthai.state.texts;
    for t in [
        "R",
        "YNTH",
        "RUNNING",
        "COMBAT",
        "STOP",
        "REPORT A PROBLEM OR FEATURE",
    ] {
        assert!(texts.iter().any(|x| x == t), "{t} is not drawn: {texts:?}");
    }
    for c in [
        "lock",
        "options",
        "minimize",
        "close",
        "activity",
        "run",
        "key Combat",
        "key Buffing",
        "key Navigation",
        "key Looting",
        "key Meta (the macro rules)",
        "key Sort",
        "force rebuff",
        "launcher Lua",
        "launcher Char",
        "report",
        "tab ranges",
        "tab files",
        "tab patrol",
        "tab remote",
        "tab quick",
    ] {
        control(&h, c);
    }
}

#[test]
fn a_key_switches_its_feature_and_run_pauses() {
    let state = in_world();
    let mut h = harness(ColourScheme::Horizon);
    running(&mut h);
    open(&mut h, &state);
    let _ = h.ui.windows.automation.take_requests();
    let key = control(&h, "key Navigation");
    click(&mut h, &state, key);
    let run = control(&h, "run");
    click(&mut h, &state, run);
    let asked = h.ui.windows.automation.take_requests();
    assert!(asked.contains(&AutomationRequest::Switch {
        feature: BotFeature::CombatRoute,
        on: true
    }));
    assert!(asked.contains(&AutomationRequest::Pause), "{asked:?}");
}

#[test]
fn a_greyed_control_asks_for_nothing() {
    let state = in_world();
    let mut h = harness(ColourScheme::Horizon);
    open(&mut h, &state);
    let _ = h.ui.windows.automation.take_requests();
    // Nothing is on: RUN is greyed; Force rebuff has nothing behind it.
    for c in ["run", "force rebuff"] {
        let r = control(&h, c);
        click(&mut h, &state, r);
    }
    assert!(h.ui.windows.automation.take_requests().is_empty());
}

#[test]
fn a_launcher_opens_pyreals_own_window() {
    let state = in_world();
    let mut h = harness(ColourScheme::Horizon);
    open(&mut h, &state);
    assert!(!h.ui.windows.is_open(WindowId::Options));
    let r = control(&h, "launcher Settings");
    click(&mut h, &state, r);
    assert!(h.ui.windows.is_open(WindowId::Options));
}

#[test]
fn a_drawer_slides_out_and_widens_the_window_keeping_the_dashboard_still() {
    let state = in_world();
    let mut h = harness(ColourScheme::Horizon);
    open(&mut h, &state);
    let width = |h: &Harness| {
        h.ui.windows
            .rects(1.0)
            .into_iter()
            .find(|(w, _)| *w == WindowId::RynthAi)
            .map(|(_, r)| r)
            .expect("open")
    };
    let before = width(&h);
    let run_before = control(&h, "run");
    let tab = control(&h, "tab ranges");
    click(&mut h, &state, tab);
    for _ in 0..30 {
        h.frame(&state);
    }
    let after = width(&h);
    assert!(after.w > before.w + 200.0, "{before:?} then {after:?}");
    let run_after = control(&h, "run");
    assert!(
        (run_after.x - run_before.x).abs() < 2.0,
        "the dashboard moved: {run_before:?} then {run_after:?}"
    );
    control(&h, "setting Monster range");
}

#[test]
fn the_options_menu_opens_and_its_switches_change_what_shows() {
    let state = in_world();
    let mut h = harness(ColourScheme::Horizon);
    open(&mut h, &state);
    let r = control(&h, "options");
    click(&mut h, &state, r);
    let item = control(&h, "menu Show Report button");
    click(&mut h, &state, item);
    assert!(!h.ui.windows.rynthai.state.prefs.show_report);
    control(&h, "menu Pop out");
}

/// Not a claim: an instrument. With `PYREAL_UI_SHOTS` set, draws the RynthAi window running,
/// each drawer out, the options menu open, and the window beside Automation and the Character
/// window, in the Horizon and Throne of Destiny schemes, into `<PYREAL_UI_SHOTS>/rynthai-*.png`.
#[test]
#[ignore = "an instrument: set PYREAL_UI_SHOTS to a folder"]
fn draw_the_rynthai_window_for_a_person_to_look_at() {
    let Some(dir) = std::env::var_os("PYREAL_UI_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).expect("the pictures' folder");
    for (scheme, name) in [
        (ColourScheme::Horizon, "horizon"),
        (ColourScheme::ThroneOfDestiny, "throne"),
    ] {
        let state = in_world();
        let (mut h, art) = harness_and_art(scheme);
        running(&mut h);
        open(&mut h, &state);
        crate::ui_shots::write(&dir.join(format!("rynthai-{name}-dash.png")), &h, &art);
        for (tab, drawer) in [
            ("tab ranges", "ranges"),
            ("tab files", "files"),
            ("tab patrol", "patrol"),
            ("tab remote", "remote"),
            ("tab quick", "mysettings"),
        ] {
            let r = control(&h, tab);
            click(&mut h, &state, r);
            for _ in 0..30 {
                h.frame(&state);
            }
            crate::ui_shots::write(
                &dir.join(format!("rynthai-{name}-drawer-{drawer}.png")),
                &h,
                &art,
            );
        }
        let r = control(&h, "options");
        click(&mut h, &state, r);
        crate::ui_shots::write(&dir.join(format!("rynthai-{name}-options.png")), &h, &art);
        let r = control(&h, "options");
        click(&mut h, &state, r);
        // Beside Pyreal's own windows.
        h.ui.windows.open(WindowId::Automation, 0.0);
        h.ui.windows.open(WindowId::Character, 0.0);
        for _ in 0..30 {
            h.frame(&state);
        }
        crate::ui_shots::write(&dir.join(format!("rynthai-{name}-beside.png")), &h, &art);

        // A file list open over its drawer, then cut by a search.
        let (mut h, art) = harness_and_art(scheme);
        running(&mut h);
        nav_list_open(&mut h, &state);
        crate::ui_shots::write(&dir.join(format!("rynthai-{name}-list-open.png")), &h, &art);
        h.input.chars = "ro".chars().collect();
        h.frame(&state);
        h.frame(&state);
        crate::ui_shots::write(
            &dir.join(format!("rynthai-{name}-list-search.png")),
            &h,
            &art,
        );

        // The Mini Remote's loot list open over its drawer.
        let (mut h, art) = harness_and_art(scheme);
        running(&mut h);
        h.ui.windows.automation.view.loot =
            Some(pyreal_horizon::ui::panels::automation::loot::LootView {
                profiles: [
                    "Salvage",
                    "(none)",
                    "Rares only",
                    "keep pyreals",
                    "Mana stones",
                ]
                .iter()
                .map(|s| (*s).to_owned())
                .collect(),
                ..Default::default()
            });
        open(&mut h, &state);
        let tab = control(&h, "tab remote");
        click(&mut h, &state, tab);
        for _ in 0..30 {
            h.frame(&state);
        }
        let field = control(&h, "remote loot");
        click(&mut h, &state, field);
        h.frame(&state);
        crate::ui_shots::write(
            &dir.join(format!("rynthai-{name}-remote-loot-list.png")),
            &h,
            &art,
        );
    }
}

/// The panel's own rect: its run key's left less its padding, to the report key's right.
fn dash(h: &Harness) -> Rect {
    let run = control(h, "run");
    let report = control(h, "report");
    Rect::new(
        run.x,
        run.y,
        report.right() - run.x,
        report.bottom() - run.y,
    )
}

#[test]
fn the_drawer_tabs_are_cut_at_the_panels_edge_and_draw_nothing_over_it() {
    let state = in_world();
    let mut h = harness(ColourScheme::Horizon);
    open(&mut h, &state);
    let d = dash(&h);
    let areas = h.ui.windows.rynthai.state.tab_areas;
    let left = areas[0].expect("tabs on the left");
    let right = areas[1].expect("tabs on the right");
    // The panel's edges are its padding (8 px) out from its controls.
    assert!(
        left.right() <= d.x - 8.0 + 0.5,
        "{left:?} reaches over {d:?}"
    );
    assert!(
        right.x >= d.right() + 8.0 - 0.5,
        "{right:?} reaches over {d:?}"
    );
    // While a drawer slides out too.
    let tab = control(&h, "tab ranges");
    click(&mut h, &state, tab);
    h.frame(&state);
    let d = dash(&h);
    let left = h.ui.windows.rynthai.state.tab_areas[0].expect("tabs on the left");
    assert!(
        left.right() <= d.x - 8.0 + 0.5,
        "{left:?} reaches over {d:?}"
    );
}

#[test]
fn bare_it_has_no_title_bar_is_moved_by_its_header_and_closed_by_its_x() {
    let state = in_world();
    let mut h = harness(ColourScheme::Horizon);
    open(&mut h, &state);
    let rect = |h: &Harness| {
        h.ui.windows
            .rects(1.0)
            .into_iter()
            .find(|(w, _)| *w == WindowId::RynthAi)
            .map(|(_, r)| r)
            .expect("open")
    };
    // The window is the panel and its tabs: nothing over the header.
    let header = control(&h, "header");
    let before = rect(&h);
    assert!(
        header.y - before.y < 12.0,
        "a title bar over {header:?} in {before:?}"
    );
    // Dragged by the header.
    h.move_to(header.x + 20.0, header.y + 8.0);
    h.frame(&state);
    h.press();
    h.frame(&state);
    h.move_to(header.x + 120.0, header.y + 68.0);
    h.frame(&state);
    h.frame(&state);
    h.release();
    h.frame(&state);
    let after = rect(&h);
    assert!(
        (after.x - before.x - 100.0).abs() < 2.0,
        "{before:?} then {after:?}"
    );
    assert!(
        (after.y - before.y - 60.0).abs() < 2.0,
        "{before:?} then {after:?}"
    );
    // What is kept is where the dashboard itself stands, its drawers' tabs aside.
    let left = h.ui.windows.rynthai.state.dash_left;
    assert_eq!(
        h.ui.windows.rynthai.state.prefs.at,
        Some((
            pyreal_primitives::num::to_i32((after.x + left).round()),
            pyreal_primitives::num::to_i32(after.y.round())
        ))
    );
    // Locked, the header holds it still.
    let lock = control(&h, "lock");
    click(&mut h, &state, lock);
    let header = control(&h, "header");
    h.move_to(header.x + 20.0, header.y + 8.0);
    h.frame(&state);
    h.press();
    h.frame(&state);
    h.move_to(header.x + 220.0, header.y + 8.0);
    h.frame(&state);
    h.release();
    h.frame(&state);
    assert!((rect(&h).x - after.x).abs() < 0.5);
    // Closed by its X, and opened again from the menu's entry.
    let x = control(&h, "close");
    click(&mut h, &state, x);
    assert!(!h.ui.windows.is_open(WindowId::RynthAi));
}

/// The run key's place, which is the dashboard's: it must not move by a pixel.
fn run_at(h: &Harness) -> (f32, f32) {
    let r = control(h, "run");
    (r.x, r.y)
}

/// `n` frames, the dashboard where `at` says on each.
fn still_for(h: &mut Harness, state: &GameState, n: usize, at: (f32, f32), what: &str) {
    for i in 0..n {
        h.frame(state);
        assert_eq!(run_at(h), at, "the dashboard moved on frame {i} of {what}");
    }
}

/// A click on the control `name`, the dashboard where `at` says on each of its frames.
fn click_still(h: &mut Harness, state: &GameState, name: &str, at: (f32, f32)) {
    let r = control(h, name);
    h.move_to(r.x + r.w / 2.0, r.y + r.h / 2.0);
    still_for(h, state, 1, at, name);
    h.press();
    still_for(h, state, 1, at, name);
    h.release();
    still_for(h, state, 1, at, name);
}

/// Open the window with the dashboard left at `saved` (and `left` out on the left), and give
/// where it stands, checked from its first frame on.
fn open_at(
    h: &mut Harness,
    state: &GameState,
    saved: Option<(i32, i32)>,
    left: Option<pyreal_rynthai_panel::Drawer>,
) -> (f32, f32) {
    h.ui.windows.rynthai.state.prefs.at = saved;
    h.ui.windows.rynthai.state.prefs.left = left;
    h.frame(state);
    h.ui.windows.open_by_name("rynthai");
    h.frame(state);
    let at = run_at(h);
    still_for(h, state, 40, at, "opening");
    at
}

/// Where the dashboard was left, the drawer out on its left, and what that start is.
type Start = (
    Option<(i32, i32)>,
    Option<pyreal_rynthai_panel::Drawer>,
    &'static str,
);

#[test]
fn the_dashboard_stays_still_on_every_frame_as_drawers_open_slide_switch_and_close() {
    let state = in_world();
    // Where the window opens of itself, against the left and right edges of the screen, and
    // where it was left with a drawer out.
    let starts: [Start; 4] = [
        (None, None, "the window's own place"),
        (Some((0, 300)), None, "the screen's left edge"),
        (Some((1920 - 340, 300)), None, "the screen's right edge"),
        (
            Some((700, 200)),
            Some(pyreal_rynthai_panel::Drawer::Remote),
            "a saved place with the Mini Remote out",
        ),
    ];
    for (saved, left, what) in starts {
        let mut h = harness(ColourScheme::Horizon);
        let at = open_at(&mut h, &state, saved, left);
        if let Some((x, y)) = saved {
            // The run key sits inside the dashboard's padding.
            assert!(
                (f64::from(at.0) - f64::from(x) - 8.0).abs() < 2.0
                    && f64::from(at.1) - f64::from(y) < 80.0,
                "{what}: the dashboard is at {at:?}, not where it was left"
            );
        }
        for (tab, frames) in [
            ("tab ranges", 30),
            ("tab files", 30),
            ("tab patrol", 4),
            ("tab remote", 30),
            ("tab remote", 30),
            ("tab quick", 30),
            ("tab ranges", 30),
            ("tab quick", 30),
            ("tab ranges", 30),
        ] {
            click_still(&mut h, &state, tab, at);
            still_for(&mut h, &state, frames, at, &format!("{what}, {tab}"));
        }
    }
}

/// Three routes, out of order, for the Nav row's list.
fn with_routes(h: &mut Harness) {
    h.ui.windows.automation.view.combat.hunt.routes = vec![
        "Zebra loop".to_owned(),
        "alpha run".to_owned(),
        "Mid route".to_owned(),
    ];
}

/// The Loaded files drawer out and the Nav row's list open over it.
fn nav_list_open(h: &mut Harness, state: &GameState) {
    with_routes(h);
    open(h, state);
    let tab = control(h, "tab files");
    click(h, state, tab);
    for _ in 0..30 {
        h.frame(state);
    }
    let nav = control(h, "file NAV");
    click(h, state, nav);
    h.frame(state);
}

#[test]
fn an_open_file_list_draws_over_the_drawers_and_takes_the_pointer_before_them() {
    let state = in_world();
    let mut h = harness(ColourScheme::Horizon);
    nav_list_open(&mut h, &state);
    let pr =
        h.ui.windows
            .rynthai
            .state
            .popup_rect
            .expect("the list is open");
    // The list's ground is solid: a flat fill of full alpha over its middle. After it, nothing
    // of the panel or its drawers is drawn over the list: what follows is cut to the list or
    // lies inside it.
    let quads = &h.list.quads;
    let (cx, cy) = (pr.x + pr.w / 2.0, pr.y + pr.h / 2.0);
    let ground = quads
        .iter()
        .position(|q| {
            q.tex.is_none()
                && q.colour >> 24 == 0xFF
                && q.dst.contains(cx, cy)
                && q.dst.w >= pr.w - 12.0
                && q.dst.h >= pr.h - 12.0
        })
        .expect("a solid ground under the list");
    let within = |r: &Rect| {
        r.x >= pr.x - 1.0
            && r.y >= pr.y - 1.0
            && r.right() <= pr.right() + 1.0
            && r.bottom() <= pr.bottom() + 1.0
    };
    for q in &quads[ground..] {
        if q.dst.intersect(&pr).is_some() {
            assert!(
                within(&q.dst),
                "{:?} is drawn over the list at {pr:?}",
                q.dst
            );
            if let Some(c) = q.clip {
                assert!(
                    within(&c),
                    "{:?}, cut to {c:?}, is drawn over the list",
                    q.dst
                );
            }
        }
    }
    // The Loot row's field lies under the list: over it, it neither lights nor shows its
    // tooltip, and a click there is the list's.
    let loot = control(&h, "file LOOT");
    let under = loot
        .intersect(&pr)
        .expect("the Loot row lies under the list");
    h.move_to(under.x + under.w / 2.0, under.y + under.h / 2.0);
    h.frame(&state);
    h.frame(&state);
    assert!(
        h.ui.windows.tip().is_none(),
        "a drawer's tooltip over the list: {:?}",
        h.ui.windows.tip()
    );
    h.press();
    h.frame(&state);
    h.release();
    h.frame(&state);
    let popup = h.ui.windows.rynthai.state.popup;
    assert!(
        !matches!(
            popup,
            Some((
                pyreal_rynthai_panel::Popup::Pick(pyreal_rynthai_panel::FileKind::Loot),
                _
            ))
        ),
        "the click went to the Loot row under the list"
    );
}

#[test]
fn a_file_list_opens_on_its_search_with_the_files_in_order_and_cuts_them_as_you_type() {
    use pyreal_horizon::ui::input::vk;
    let state = in_world();
    let mut h = harness(ColourScheme::Horizon);
    nav_list_open(&mut h, &state);
    // The search box is the list's top line and has the keyboard.
    let search = control(&h, "pick search");
    let rows: Vec<Rect> = ["pick alpha run", "pick Mid route", "pick Zebra loop"]
        .iter()
        .map(|n| control(&h, n))
        .collect();
    assert!(search.bottom() <= rows[0].y, "{search:?} over {rows:?}");
    assert!(
        rows[0].y < rows[1].y && rows[1].y < rows[2].y,
        "not in alphabetical order: {rows:?}"
    );
    assert!(h.ui.text_focus, "the search box doesn't have the keyboard");
    // Typing cuts the list as it goes.
    h.input.chars = "RO".chars().collect();
    h.frame(&state);
    h.frame(&state);
    let names: Vec<&String> =
        h.ui.windows
            .rynthai
            .state
            .controls
            .iter()
            .map(|(n, _)| n)
            .collect();
    assert!(names.iter().any(|n| *n == "pick Mid route"), "{names:?}");
    assert!(
        !names
            .iter()
            .any(|n| *n == "pick alpha run" || *n == "pick Zebra loop"),
        "{names:?}"
    );
    assert!(h.ui.text_focus, "typing let go of the box");
    // Enter picks the first left: Mid route, the third in the list.
    h.input.keys.push(vk::ENTER);
    h.frame(&state);
    assert!(
        h.ui.windows.rynthai.state.popup.is_none(),
        "Enter left the list open"
    );
    let asked = format!("{:?}", h.ui.windows.automation.combat_requests());
    assert!(asked.contains("Route(2)"), "{asked}");
    // Escape closes it, and opening it again starts the search afresh.
    let nav = control(&h, "file NAV");
    click(&mut h, &state, nav);
    h.frame(&state);
    assert!(h.ui.windows.rynthai.state.pick_search.is_empty());
    h.input.keys.push(vk::ESCAPE);
    h.frame(&state);
    assert!(
        h.ui.windows.rynthai.state.popup.is_none(),
        "Escape left the list open"
    );
}

#[test]
fn every_drawers_labels_end_before_their_fields_in_both_schemes() {
    let state = in_world();
    for scheme in [ColourScheme::Horizon, ColourScheme::ThroneOfDestiny] {
        let (mut h, _art) = harness_and_art(scheme);
        running(&mut h);
        open(&mut h, &state);
        for tab in [
            "tab ranges",
            "tab files",
            "tab patrol",
            "tab remote",
            "tab quick",
        ] {
            let r = control(&h, tab);
            click(&mut h, &state, r);
            for _ in 0..30 {
                h.frame(&state);
            }
            let controls = &h.ui.windows.rynthai.state.controls;
            let mut checked = 0;
            for (name, label) in controls {
                let Some(what) = name.strip_prefix("label ") else {
                    continue;
                };
                let field = control(&h, &format!("field {what}"));
                assert!(
                    label.right() <= field.x + 0.5,
                    "{scheme:?}, {tab}: the label {what} at {label:?} runs into its field at {field:?}"
                );
                checked += 1;
            }
            assert!(checked > 0, "{scheme:?}, {tab}: no labels drawn");
        }
    }
}
