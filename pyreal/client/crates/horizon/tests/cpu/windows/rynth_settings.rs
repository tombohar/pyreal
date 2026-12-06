//! The RynthAi Settings window: RynthAi's Settings ported as it is, a row for each of its
//! settings. The tabs and rows follow RynthAi's schema; a ported row reads and writes a Pyreal
//! setting; every other row is greyed, takes no press and says NOT PORTED YET; Hide not-ported
//! rows leaves the greyed out; the dashboard's Settings launcher opens it. An instrument draws it
//! into PNG files for a person to look at.

use std::sync::Arc;

use pyreal_horizon::art::Art;
use pyreal_horizon::draw::{DrawList, Rect};
use pyreal_horizon::options::HorizonOptions;
use pyreal_horizon::ui::game::GameState;
use pyreal_horizon::ui::input::{vk, InputFrame};
use pyreal_horizon::ui::panels::automation::{
    AutomationRequest, CombatRequest, FeatureView, LootAsk, LootView, ReachView, RechargeAsk,
    RechargeView, HuntAsk,
};
use pyreal_horizon::ui::panels::rynth_settings::{self, audit, ports, Bind, Cond, Kind, Status, Val};
use pyreal_horizon::ui::panels::WindowId;
use pyreal_horizon::ui::scheme::ColourScheme;
use pyreal_horizon::ui::HorizonUi;
use pyreal_plugin_api::BotFeature;
use pyreal_rynthai_panel::Setting;

use super::automation::{breaks_text_rules, click_rect, in_world};
use crate::Harness;

/// RynthAi's tabs in its order.
const TABS: [&str; 14] = [
    "Interface",
    "Game Client",
    "Hotkeys",
    "General",
    "Recharge",
    "Combat",
    "Spell Combat",
    "Ranges",
    "Navigation",
    "Buffing",
    "Looting",
    "Inventory",
    "Vendoring",
    "Diagnostics",
];

const LINES: [&str; 14] = [
    "health_below",
    "health_emergency_below",
    "stamina_to_health_below",
    "stamina_to_health_stamina",
    "stamina_below",
    "restam_to",
    "mana_below",
    "health_idle_below",
    "stamina_idle_below",
    "mana_idle_below",
    "health_others_below",
    "stamina_others_below",
    "mana_others_below",
    "recovery_retry_ms",
];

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

/// A character in the world whose run controller has told every view the window reads.
fn fed(h: &mut Harness) {
    let a = &mut h.ui.windows.automation.view;
    a.combat.reach = Some(ReachView {
        monster: 50,
        ring: 5,
        blast: 0,
        nav_tenths: 15,
    });
    a.loot = Some(LootView {
        profiles: vec!["Standard".into(), "Rares".into()],
        profile: Some("Rares".into()),
        fellows: false,
        chests: true,
        combine_bags: true,
        range: 20,
        ..LootView::default()
    });
    a.recharge = Some(RechargeView {
        lines: LINES.iter().map(|k| (*k, 40)).collect(),
        failsafe_recall: false,
        held: [false; 3],
    });
    for f in [BotFeature::Loot, BotFeature::SelfBuff] {
        a.features.insert(
            f,
            FeatureView {
                on: false,
                ..FeatureView::default()
            },
        );
    }
}

fn opened() -> (Harness, GameState) {
    let state = in_world();
    let (mut h, _) = harness_and_art(ColourScheme::Horizon);
    h.frame(&state);
    h.ui.windows.open_by_name("rynth-settings");
    fed(&mut h);
    for _ in 0..4 {
        h.frame(&state);
    }
    let _ = h.ui.windows.automation.take_requests();
    let _ = h.ui.windows.automation.take_combat_requests();
    (h, state)
}

fn find(h: &Harness, name: &str) -> Option<Rect> {
    h.ui.windows
        .rynth_settings
        .controls
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, r)| *r)
}

fn control(h: &Harness, name: &str) -> Rect {
    find(h, name).unwrap_or_else(|| {
        let all: Vec<&String> =
            h.ui.windows
                .rynth_settings
                .controls
                .iter()
                .map(|(n, _)| n)
                .collect();
        panic!("no control {name:?} in {all:?}")
    })
}

fn shows(h: &Harness, text: &str) -> bool {
    h.ui.windows.rynth_settings.texts.iter().any(|t| t == text)
}

fn window(h: &Harness) -> Rect {
    h.ui.windows
        .rects(1.0)
        .into_iter()
        .find(|(w, _)| *w == WindowId::RynthSettings)
        .map(|(_, r)| r)
        .expect("open")
}

fn tab(h: &mut Harness, state: &GameState, name: &str) {
    let r = control(h, &format!("tab {name}"));
    click_rect(h, state, r);
    assert_eq!(
        rynth_settings::tabs()[h.ui.windows.rynth_settings.tab].name,
        name
    );
}

/// Scrolls the rows until the control `name` is in sight, and its place.
fn reach(h: &mut Harness, state: &GameState, name: &str) -> Rect {
    h.ui.windows.rynth_settings.scroll = 0.0;
    h.frame(state);
    let win = window(h);
    let top = control(h, "hide not ported").bottom() + 4.0;
    for _ in 0..80 {
        let r = control(h, name);
        if r.y >= top && r.bottom() < win.bottom() - 30.0 {
            return r;
        }
        h.ui.windows.rynth_settings.scroll += 120.0;
        h.frame(state);
        h.frame(state);
    }
    control(h, name)
}

/// Presses the control `name` where it stands.
fn press(h: &mut Harness, state: &GameState, name: &str) {
    let r = control(h, name);
    click_rect(h, state, r);
}

fn click(h: &mut Harness, state: &GameState, name: &str) {
    let r = reach(h, state, name);
    click_rect(h, state, r);
}

/// What the run controller was asked since the last call.
fn asked(h: &mut Harness) -> Vec<AutomationRequest> {
    h.ui.windows.automation.take_requests()
}

fn combat_asked(h: &mut Harness) -> Vec<CombatRequest> {
    h.ui.windows.automation.take_combat_requests()
}

#[test]
fn it_opens_by_name_and_the_dashboards_settings_launcher_opens_it() {
    let (h, _) = opened();
    assert!(h.ui.windows.is_open(WindowId::RynthSettings));
    assert_eq!(
        WindowId::from_name("rynthai-settings"),
        Some(WindowId::RynthSettings)
    );
    // Pyreal's own Options stays its own window.
    assert!(!h.ui.windows.is_open(WindowId::Options));
}

#[test]
fn the_tabs_and_their_rows_are_rynthais_in_its_order() {
    let tabs = rynth_settings::tabs();
    let names: Vec<&str> = tabs.iter().map(|t| t.name).collect();
    assert_eq!(names, TABS);
    // The group headings stand over the first tab of each group.
    let groups: Vec<(&str, Option<&str>)> = tabs.iter().map(|t| (t.name, t.group)).collect();
    assert_eq!(groups[0].1, Some("RynthCore \u{b7} this PC"));
    assert_eq!(groups[3].1, Some("RynthAi \u{b7} saved in the profile"));
    assert_eq!(groups[13].1, Some("Support"));
    assert_eq!(groups.iter().filter(|(_, g)| g.is_some()).count(), 3);
    // RynthAi's schema holds 353 rows a person can set or press, in 64 sections.
    let rows: usize = tabs
        .iter()
        .map(|t| t.rows.iter().filter(|r| r.is_setting()).count())
        .sum();
    assert_eq!(rows, 353);
    let sections: usize = tabs
        .iter()
        .map(|t| t.rows.iter().filter(|r| matches!(r.kind, Kind::Section)).count())
        .sum();
    assert_eq!(sections, 64);
    // Ids are unique, and every row a condition names is there.
    let mut ids: Vec<&str> = rynth_settings::setting_rows().map(|(_, r)| r.id).collect();
    ids.sort_unstable();
    let before = ids.len();
    ids.dedup();
    assert_eq!(before, ids.len(), "ids are unique");
    for (_, r) in tabs.iter().flat_map(|t| t.rows.iter().map(move |r| (t, r))) {
        match r.when {
            Cond::Is(i) | Cond::Not(i) | Cond::Eq(i, _) | Cond::Ne(i, _) | Cond::Filled(i) => {
                assert!(ids.binary_search(&i).is_ok(), "{} names {i}", r.label);
            }
            Cond::Always | Cond::Never => {}
        }
    }
}

#[test]
fn the_window_draws_the_sidebar_header_and_summary() {
    let (mut h, state) = opened();
    for name in TABS {
        control(&h, &format!("tab {name}"));
    }
    for group in ["RynthCore \u{b7} this PC", "RynthAi \u{b7} saved in the profile", "Support"] {
        assert!(shows(&h, group), "{group}");
    }
    assert!(shows(&h, "Advanced Settings > Interface"));
    // Per-tab counts on the sidebar tabs.
    let (ported, total) = ports::totals();
    assert!(shows(&h, "0/74"), "{:?}", h.ui.windows.rynth_settings.texts);
    tab(&mut h, &state, "Recharge");
    h.frame(&state);
    assert!(shows(&h, "Advanced Settings > Recharge"));
    assert!(shows(&h, "10/16"));
    let summary = format!("{ported} of {total} settings are ported (this tab 10 of 16).");
    assert!(
        h.ui.windows
            .rynth_settings
            .texts
            .iter()
            .any(|t| t.contains(&summary)),
        "{summary} in {:?}",
        h.ui.windows.rynth_settings.texts
    );
    // Pyreal's own Options is a button away.
    press(&mut h, &state, "pyreal options");
    assert!(h.ui.windows.is_open(WindowId::Options));
}

#[test]
fn every_row_a_tab_shows_is_drawn() {
    let (mut h, state) = opened();
    for (i, t) in rynth_settings::tabs().iter().enumerate() {
        tab(&mut h, &state, t.name);
        h.frame(&state);
        for row in t.rows.iter().filter(|r| r.is_setting()) {
            if !matches!(row.when, Cond::Always) {
                continue;
            }
            let name = match row.kind {
                Kind::Int { .. } | Kind::Float { .. } => format!("{} box", row.id),
                Kind::Trace => format!("{} all on", row.id),
                _ => row.id.to_owned(),
            };
            assert!(
                find(&h, &name).is_some(),
                "tab {i} {}: {} has no control {name}",
                t.name,
                row.label
            );
        }
    }
}

/// The rows of the tabs named, which are not ported and are drawn.
fn greyed_rows(tabs: &[&str]) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut out = Vec::new();
    for t in rynth_settings::tabs().iter().filter(|t| tabs.contains(&t.name)) {
        for r in t.rows.iter().filter(|r| r.is_setting()) {
            if !matches!(r.when, Cond::Always) || ports::port_of(r.id).is_some() {
                continue;
            }
            let name = match r.kind {
                Kind::Int { .. } | Kind::Float { .. } => "up",
                Kind::Combo { .. } | Kind::Button { .. } | Kind::Bool { .. } => "",
                _ => continue,
            };
            out.push((t.name, r.id, name));
        }
    }
    out
}

#[test]
fn a_row_with_nothing_behind_it_is_greyed_and_cannot_be_pressed_or_changed() {
    let (mut h, state) = opened();
    let before_prefs = h.ui.windows.rynthai.state.prefs.clone();
    let mut pressed = 0;
    for (tab_name, id, part) in greyed_rows(&["Combat", "Looting", "Navigation", "General"]) {
        tab(&mut h, &state, tab_name);
        let name = if part.is_empty() {
            id.to_owned()
        } else {
            format!("{id} {part}")
        };
        let at = reach(&mut h, &state, &name);
        click_rect(&mut h, &state, at);
        assert!(asked(&mut h).is_empty(), "{id} asked the run controller");
        assert!(combat_asked(&mut h).is_empty(), "{id} asked Auto-Combat");
        assert!(!h.ui.windows.rynth_settings.takes_escape(), "{id} opened a list");
        assert!(!h.ui.windows.is_open(WindowId::Options), "{id} opened a window");
        pressed += 1;
    }
    assert!(pressed > 60, "{pressed} greyed rows pressed");
    assert_eq!(h.ui.windows.rynthai.state.prefs, before_prefs);
}

#[test]
fn a_greyed_row_carries_the_badge_and_a_tooltip_saying_what_is_missing() {
    let (mut h, state) = opened();
    tab(&mut h, &state, "Combat");
    h.frame(&state);
    assert!(shows(&h, "NOT PORTED YET"));
    let name = "combat/targeting/target-lock";
    let r = reach(&mut h, &state, name);
    h.move_to(r.x + 4.0, r.y + 4.0);
    for _ in 0..40 {
        h.frame(&state);
    }
    let gap = ports::GAPS
        .iter()
        .find(|g| name.starts_with(g.prefix))
        .expect("a gap");
    let line = format!("NOT PORTED YET: {}", gap.missing);
    assert!(shows(&h, &line), "{line} in {:?}", h.ui.windows.rynth_settings.texts);
    // RynthAi's own tooltip follows it.
    assert!(
        h.ui.windows
            .rynth_settings
            .texts
            .iter()
            .any(|t| t.starts_with("On: keeps the target it picked")),
        "{:?}",
        h.ui.windows.rynth_settings.texts
    );
}

#[test]
fn hide_not_ported_rows_leaves_only_the_rows_that_work() {
    let (mut h, state) = opened();
    tab(&mut h, &state, "Ranges");
    h.frame(&state);
    assert!(!h.ui.windows.rynth_settings.hide_missing, "off at first");
    for id in [
        "ranges/standard-ranges-yards/approach-range",
        "ranges/standard-ranges-yards/disengage-range",
        "ranges/corpse-acquisition-yards/corpse-min-yd",
    ] {
        assert!(find(&h, &format!("{id} box")).is_some(), "{id}");
    }
    press(&mut h, &state, "hide not ported");
    h.frame(&state);
    assert!(h.ui.windows.rynth_settings.hide_missing);
    for id in [
        "ranges/standard-ranges-yards/approach-range",
        "ranges/standard-ranges-yards/disengage-range",
        "ranges/corpse-acquisition-yards/corpse-min-yd",
    ] {
        assert!(find(&h, &format!("{id} box")).is_none(), "{id} left out");
    }
    for id in [
        "ranges/standard-ranges-yards/monster-range",
        "ranges/standard-ranges-yards/ring-range",
        "ranges/corpse-acquisition-yards/corpse-max-yd",
    ] {
        assert!(find(&h, &format!("{id} box")).is_some(), "{id} kept");
    }
    // A tab with nothing ported shows no row at all, and no heading.
    tab(&mut h, &state, "Interface");
    h.frame(&state);
    assert!(!shows(&h, "NOT PORTED YET"));
    assert!(!shows(&h, "Look"));
    // Off again, they are back.
    press(&mut h, &state, "hide not ported");
    h.frame(&state);
    assert!(shows(&h, "NOT PORTED YET"));
    assert!(shows(&h, "Look"));
}

#[test]
fn a_ported_number_writes_through_by_arrows_and_by_typing() {
    let (mut h, state) = opened();
    tab(&mut h, &state, "Recharge");
    let id = "recharge/in-combat-target-within-monster-range/heal-at";
    click(&mut h, &state, &format!("{id} up"));
    assert_eq!(
        asked(&mut h),
        [AutomationRequest::Recharge(RechargeAsk::Line("health_below", 41))]
    );
    // Shown at once.
    let line = h.ui.windows.automation.view.recharge.as_ref().expect("fed").lines[0];
    assert_eq!(line, ("health_below", 41));
    for (typed, want) in [("55", 55), ("500", 100)] {
        click(&mut h, &state, &format!("{id} box"));
        h.input.chars = typed.chars().collect();
        h.frame(&state);
        h.input.keys.push(vk::ENTER);
        h.frame(&state);
        h.frame(&state);
        assert_eq!(
            asked(&mut h),
            [AutomationRequest::Recharge(RechargeAsk::Line("health_below", want))],
            "{typed}"
        );
    }
    // The number's box is big enough to use.
    let r = control(&h, &format!("{id} box"));
    assert!(r.w >= 60.0 && r.h >= 20.0, "{r:?}");
    // Another row of the same drawer asks its own line.
    click(
        &mut h,
        &state,
        "recharge/kits-potions/emergency-heal-at down",
    );
    assert_eq!(
        asked(&mut h),
        [AutomationRequest::Recharge(RechargeAsk::Line(
            "health_emergency_below",
            39
        ))]
    );
}

#[test]
fn ranges_hunting_and_the_corpse_range_write_through_in_their_own_units() {
    let (mut h, state) = opened();
    tab(&mut h, &state, "Ranges");
    click(&mut h, &state, "ranges/standard-ranges-yards/monster-range up");
    let asks = combat_asked(&mut h);
    assert_eq!(asks.len(), 1, "{asks:?}");
    assert!(matches!(
        asks[0],
        CombatRequest::Reach(pyreal_horizon::ui::panels::automation::ReachAsk::Monster(51))
    ));
    // The corpse range is in yards on RynthAi's row and in metres in Pyreal.
    click(
        &mut h,
        &state,
        "ranges/corpse-acquisition-yards/corpse-max-yd box",
    );
    h.input.chars = "50".chars().collect();
    h.frame(&state);
    h.input.keys.push(vk::ENTER);
    h.frame(&state);
    h.frame(&state);
    let asks = asked(&mut h);
    assert!(
        matches!(&asks[..], [AutomationRequest::Loot(LootAsk::Range(46))]),
        "{asks:?}"
    );
    tab(&mut h, &state, "Navigation");
    click(&mut h, &state, "navigation/outdoor-hunt/hunt-range-yd up");
    let asks = combat_asked(&mut h);
    assert!(
        matches!(&asks[..], [CombatRequest::Hunt(HuntAsk::Range(n))] if *n > 0),
        "{asks:?}"
    );
}

#[test]
fn switches_and_lists_write_through_and_a_choice_pyreal_cant_do_is_greyed() {
    let (mut h, state) = opened();
    tab(&mut h, &state, "Buffing");
    click(&mut h, &state, "buffing/top/enable-buffing");
    assert_eq!(
        asked(&mut h),
        [AutomationRequest::Switch {
            feature: BotFeature::SelfBuff,
            on: true
        }]
    );
    tab(&mut h, &state, "Looting");
    click(&mut h, &state, "looting/top/loot-nearby-chests");
    assert_eq!(asked(&mut h), [AutomationRequest::Loot(LootAsk::Chests(false))]);
    // The profile list is the folder's, with the Keep marks only first.
    click(&mut h, &state, "looting/top/loot-profile");
    assert!(h.ui.windows.rynth_settings.takes_escape(), "the list is open");
    press(&mut h, &state, "looting/top/loot-profile item 1");
    assert_eq!(
        asked(&mut h),
        [AutomationRequest::Loot(LootAsk::Profile(Some("Standard".into())))]
    );
    // Loot From: RynthAi's three choices, the last greyed.
    click(&mut h, &state, "looting/corpse-ownership/loot-from");
    press(&mut h, &state, "looting/corpse-ownership/loot-from item 2");
    assert!(asked(&mut h).is_empty(), "All Corpses is not Pyreal's");
    press(&mut h, &state, "looting/corpse-ownership/loot-from item 1");
    assert_eq!(asked(&mut h), [AutomationRequest::Loot(LootAsk::Fellows(true))]);
    // Stop Macro On Death is Staying Safe's Stop.
    tab(&mut h, &state, "General");
    click(&mut h, &state, "general/safety-stops/stop-macro-on-death");
    let asks = combat_asked(&mut h);
    assert!(
        matches!(&asks[..], [CombatRequest::StaySafe(c)] if c.after_death == 2),
        "{asks:?}"
    );
}

#[test]
fn a_ported_row_without_a_character_is_greyed_and_asks_nothing() {
    let state = in_world();
    let (mut h, _) = harness_and_art(ColourScheme::Horizon);
    h.frame(&state);
    h.ui.windows.open_by_name("rynth-settings");
    for _ in 0..4 {
        h.frame(&state);
    }
    tab(&mut h, &state, "Recharge");
    click(
        &mut h,
        &state,
        "recharge/in-combat-target-within-monster-range/heal-at up",
    );
    assert!(asked(&mut h).is_empty());
}

#[test]
fn every_ported_row_resolves_to_a_setting_pyreal_has() {
    assert!(ports::mistakes().is_empty(), "{:?}", ports::mistakes());
    let state = in_world();
    let (mut h, _) = harness_and_art(ColourScheme::Horizon);
    h.frame(&state);
    fed(&mut h);
    let live = h.ui.windows.rynth_live(&state);
    for port in ports::PORTS {
        match port.bind {
            Bind::Open(id) => assert!(h.ui.windows.offers(id)),
            _ => assert!(live.contains_key(port.id), "{} has no value", port.id),
        }
        // A dashboard setting has its entry in My settings.
        if let Some(s) = port.pin {
            assert_eq!(port.bind, Bind::Setting(s), "{}", port.id);
        }
        let row = rynth_settings::setting_rows()
            .map(|(_, r)| r)
            .find(|r| r.id == port.id)
            .expect("its row");
        if let (Some(v), Kind::Int { min, max, .. }) = (live.get(port.id), row.kind) {
            if let Val::Num(n) = v {
                assert!(
                    *n >= f64::from(min) - 1.0 && *n <= f64::from(max) + 1.0,
                    "{}: {n} outside {min} to {max}",
                    port.id
                );
            }
        }
    }
    // Every row has a port or says what it lacks.
    for (_, r) in rynth_settings::setting_rows() {
        assert!(ports::status(r.id).is_some(), "{}", r.id);
    }
    let ported = rynth_settings::setting_rows()
        .filter(|(_, r)| matches!(ports::status(r.id), Some(Status::Ported(_))))
        .count();
    assert_eq!(ported, ports::PORTS.len());
}

#[test]
fn a_dashboard_setting_is_pinned_from_its_row_and_other_rows_offer_nothing() {
    let (mut h, state) = opened();
    tab(&mut h, &state, "Ranges");
    let r = reach(&mut h, &state, "ranges/standard-ranges-yards/monster-range box");
    h.move_to(r.x - 100.0, r.y + r.h / 2.0);
    h.frame(&state);
    h.input.pressed[1] = true;
    h.frame(&state);
    h.frame(&state);
    let item = control(&h, "pin menu");
    click_rect(&mut h, &state, item);
    assert_eq!(
        h.ui.windows.rynthai.state.prefs.pinned,
        [Setting::MonsterRange]
    );
    // Pressed again it is taken out.
    let r = reach(&mut h, &state, "ranges/standard-ranges-yards/monster-range box");
    h.move_to(r.x - 100.0, r.y + r.h / 2.0);
    h.frame(&state);
    h.input.pressed[1] = true;
    h.frame(&state);
    h.frame(&state);
    press(&mut h, &state, "pin menu");
    assert!(h.ui.windows.rynthai.state.prefs.pinned.is_empty());
    // A row the dashboard has no entry for has no menu.
    tab(&mut h, &state, "Navigation");
    let r = reach(&mut h, &state, "navigation/outdoor-hunt/hunt-range-yd box");
    h.move_to(r.x - 100.0, r.y + r.h / 2.0);
    h.frame(&state);
    h.input.pressed[1] = true;
    h.frame(&state);
    h.frame(&state);
    assert!(find(&h, "pin menu").is_none());
}

#[test]
fn a_per_monster_button_opens_the_monsters_window() {
    let (mut h, state) = opened();
    tab(&mut h, &state, "Spell Combat");
    click(
        &mut h,
        &state,
        "spell-combat/attack-spell-shapes-default-monster/per-monster",
    );
    assert!(h.ui.windows.is_open(WindowId::Monsters));
}

#[test]
fn the_audit_is_written_from_the_tables_and_matches_the_file_kept_with_the_code() {
    let text = audit::markdown();
    let (ported, total) = ports::totals();
    assert!(text.contains(&format!("{ported} of {total} settings are ported")));
    for t in TABS {
        assert!(text.contains(&format!("## {t} (")), "{t}");
    }
    assert!(text.contains("## What to build next"));
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../docs/rynthai-settings-port.md");
    if std::env::var_os("PYREAL_UPDATE_AUDIT").is_some() {
        std::fs::write(&path, &text).expect("the audit is written");
    }
    let kept = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
    assert!(
        kept == text,
        "docs/rynthai-settings-port.md is out of date: run this test with PYREAL_UPDATE_AUDIT=1"
    );
}

#[test]
fn what_the_port_says_for_itself_follows_the_text_rules() {
    let mut all: Vec<String> = Vec::new();
    for g in ports::GAPS {
        all.push(g.missing.to_owned());
        all.push(g.group.to_owned());
    }
    for p in ports::PORTS {
        all.push(p.note.to_owned());
        all.push(p.bind.says());
        all.extend(p.greyed_items.iter().map(|(_, w)| (*w).to_owned()));
    }
    let bad: Vec<String> = all
        .iter()
        .filter_map(|t| breaks_text_rules(t).map(|why| format!("{why}: {t}")))
        .collect();
    assert!(bad.is_empty(), "{bad:#?}");
    let (mut h, state) = opened();
    for t in ["Combat", "Recharge", "Looting"] {
        tab(&mut h, &state, t);
        h.frame(&state);
        for line in &h.ui.windows.rynth_settings.texts {
            // RynthAi's own labels and tooltips are kept as they are; the port's sentences are not.
            if line.starts_with("NOT PORTED YET:") || line.contains("settings are ported") {
                assert_eq!(breaks_text_rules(line), None, "{line:?}");
            }
        }
    }
}

#[test]
fn every_control_is_big_enough() {
    let (mut h, state) = opened();
    for t in ["Recharge", "Looting", "Navigation"] {
        tab(&mut h, &state, t);
        h.frame(&state);
        for (name, r) in &h.ui.windows.rynth_settings.controls {
            if name.ends_with("label") {
                continue;
            }
            assert!(r.h >= 16.0 && r.w >= 16.0, "{name}: {r:?}");
        }
    }
}

/// An instrument: the window on three of its tabs, into `<PYREAL_UI_SHOTS>/rynth-settings-*.png`.
#[test]
#[ignore = "an instrument: set PYREAL_UI_SHOTS to a folder"]
fn draw_the_rynth_settings_window_for_a_person_to_look_at() {
    let Some(dir) = std::env::var_os("PYREAL_UI_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).expect("the pictures' folder");
    let state = in_world();
    for (scheme, scheme_name) in [(ColourScheme::Horizon, "horizon")] {
        for name in ["Recharge", "Combat", "Navigation", "Looting", "Interface"] {
            let (mut h, art) = harness_and_art(scheme);
            h.frame(&state);
            h.ui.windows.open_by_name("rynth-settings");
            fed(&mut h);
            for _ in 0..20 {
                h.frame(&state);
            }
            tab(&mut h, &state, name);
            for _ in 0..10 {
                h.frame(&state);
            }
            h.move_to(0.0, 0.0);
            h.frame(&state);
            crate::ui_shots::write(
                &dir.join(format!("rynth-settings-{}-{scheme_name}.png", name.to_lowercase())),
                &h,
                &art,
            );
        }
    }
}
