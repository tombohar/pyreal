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
    assert_eq!(
        h.ui.windows.rynthai.state.prefs.at,
        Some((
            pyreal_primitives::num::to_i32(after.x.round()),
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
