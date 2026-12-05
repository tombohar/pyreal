//! Panels popped out into windows of their own: Pop Out where the window host offers them, the
//! panel gone from the game's window and drawn on its own with Dock under it, its pointer its own,
//! and its ways back.

use pyreal_client_contract::window::PopoutEvent;
use pyreal_horizon::clients::ClientsRequest;
use pyreal_horizon::draw::Rect;
use pyreal_horizon::ui::game::GameState;
use pyreal_horizon::ui::input::vk;
use pyreal_horizon::ui::panels::popout::{self, Pane};
use pyreal_horizon::ui::panels::WindowId;

use crate::screens::play_several::four;
use crate::Harness;

pub(crate) fn in_world() -> GameState {
    GameState {
        in_world: true,
        connected: true,
        name: "Aldric".into(),
        world: Some("Leafcull".into()),
        ..GameState::default()
    }
}

/// The Clients window open in the world, on a host that offers popped-out windows or does not.
pub(crate) fn clients_open(offered: bool) -> Harness {
    let mut h = Harness::with_built_in_art();
    h.ui.popouts_offered = offered;
    h.ui.windows.clients = Some(four());
    let state = in_world();
    h.frame(&state);
    h.ui.windows.open(WindowId::Clients, h.ui.time - 1.0);
    h.frame(&state);
    h.frame(&state);
    h
}

pub(crate) fn press_at(h: &mut Harness, state: &GameState, r: Rect) {
    h.move_to(r.x + r.w / 2.0, r.y + r.h / 2.0);
    h.frame(state);
    h.press();
    h.frame(state);
    h.release();
    h.frame(state);
    h.frame(state);
}

fn placed(h: &Harness, id: WindowId) -> Option<Rect> {
    let k = h.ui.layout_scale(h.screen);
    h.ui.windows
        .rects(k)
        .into_iter()
        .find(|(w, _)| *w == id)
        .map(|(_, r)| r)
}

/// The size of `id`'s own window at the game window's layout scale.
pub(crate) fn pane_size(h: &Harness, id: WindowId) -> (f32, f32) {
    let k = h.ui.layout_scale(h.screen);
    let (w, ht) = popout::size(id);
    (w * k, ht * k)
}

/// A frame of the game's window, then one of `id`'s own.
pub(crate) fn pane_frame(h: &mut Harness, pane: &mut Pane, id: WindowId, state: &GameState) {
    h.frame(state);
    let k = h.ui.layout_scale(h.screen);
    let size = pane_size(h, id);
    h.ui.popout_frame(pane, (size, k), 1.0 / 60.0, state, id);
}

fn pane_press(h: &mut Harness, pane: &mut Pane, id: WindowId, state: &GameState, r: Rect) {
    let events = [
        PopoutEvent::PointerMoved {
            x: f64::from(r.x + r.w / 2.0),
            y: f64::from(r.y + r.h / 2.0),
        },
        PopoutEvent::Button {
            button: 0,
            pressed: true,
        },
        PopoutEvent::Button {
            button: 0,
            pressed: false,
        },
    ];
    for event in events {
        assert!(!pane.event(event, 1000));
        pane_frame(h, pane, id, state);
    }
}

fn control(h: &Harness, name: &str) -> Rect {
    h.ui.windows
        .clients_drawn
        .controls
        .iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("no {name:?}"))
        .1
}

#[test]
fn a_host_with_no_windows_to_give_gets_no_pop_out_and_nothing_moves() {
    let state = in_world();
    let mut h = clients_open(false);
    let k = h.ui.layout_scale(h.screen);
    assert!(h.ui.windows.popout_buttons.is_empty());
    let r = placed(&h, WindowId::Clients).expect("the window");
    assert!((r.h - WindowId::Clients.geometry().0 .1 * k).abs() < 0.5);
    h.ui.windows.pop_out(WindowId::Clients);
    h.frame(&state);
    assert!(h.ui.popped_out().is_empty());
    assert!(placed(&h, WindowId::Clients).is_some());
}

#[test]
fn pop_out_takes_the_panel_from_the_game_s_window_and_its_escape() {
    let state = in_world();
    let mut h = clients_open(true);
    let button = h.ui.windows.popout_buttons[&WindowId::Clients];
    let frame = placed(&h, WindowId::Clients).expect("the window");
    assert!(
        frame.contains(button.x, button.y) && frame.contains(button.right(), button.bottom()),
        "Pop Out stands in its window"
    );
    // Clear of the panel's own buttons.
    assert!(control(&h, "Log Out All").bottom() <= button.y);
    press_at(&mut h, &state, button);
    assert_eq!(h.ui.popped_out(), [WindowId::Clients]);
    assert!(h.ui.windows.is_open(WindowId::Clients), "open still");
    assert!(placed(&h, WindowId::Clients).is_none());
    assert!(!h.ui.windows.any_open(), "nothing over the game's window");
    h.ui.windows.clients_drawn.controls.clear();
    h.input.keys.push(vk::ESCAPE);
    h.frame(&state);
    assert!(
        h.ui.windows.clients_drawn.controls.is_empty(),
        "not drawn on the game's window"
    );
    assert!(h.ui.windows.is_open(WindowId::Clients), "Escape is not its");
}

#[test]
fn a_popped_out_panel_takes_its_own_pointer_and_dock_puts_it_back_where_it_stood() {
    let state = in_world();
    let mut h = clients_open(true);
    let stood = placed(&h, WindowId::Clients).expect("the window");
    h.ui.windows.pop_out(WindowId::Clients);
    let mut pane = Pane::default();
    let id = WindowId::Clients;
    pane_frame(&mut h, &mut pane, id, &state);
    pane_frame(&mut h, &mut pane, id, &state);
    assert!(!pane.list.quads.is_empty());
    let (w, ht) = pane_size(&h, id);
    let all = control(&h, "Log Out All");
    let dock = h.ui.windows.popout_buttons[&id];
    for r in [all, dock] {
        assert!(
            r.x >= 0.0 && r.y >= 0.0 && r.right() <= w && r.bottom() <= ht,
            "{r:?}"
        );
    }
    assert!(all.bottom() <= dock.y);
    // The same place on the game's window is not the panel's.
    press_at(&mut h, &state, all);
    assert!(h.ui.windows.clients_requests.is_empty());
    h.move_to(0.0, 0.0);
    pane_press(&mut h, &mut pane, id, &state, all);
    assert_eq!(
        std::mem::take(&mut h.ui.windows.clients_requests),
        [ClientsRequest::LogOutAll]
    );
    pane_press(&mut h, &mut pane, id, &state, dock);
    assert!(h.ui.popped_out().is_empty());
    h.frame(&state);
    let back = placed(&h, id).expect("back in the game's window");
    assert!((back.x - stood.x).abs() < 0.5 && (back.y - stood.y).abs() < 0.5);
}

#[test]
fn closing_its_window_docks_a_panel_and_closing_the_panel_closes_its_window() {
    let state = in_world();
    let mut h = clients_open(true);
    let id = WindowId::Clients;
    h.ui.windows.pop_out(id);
    h.frame(&state);
    assert!(Pane::default().event(PopoutEvent::CloseRequested, 0));
    h.ui.windows.dock(id);
    assert!(h.ui.popped_out().is_empty());
    assert!(h.ui.windows.is_open(id), "docked, not closed");

    h.ui.windows.pop_out(id);
    h.ui.windows.toggle(id, h.ui.time);
    h.frame(&state);
    assert!(h.ui.popped_out().is_empty(), "closed with its panel");
    h.ui.windows.toggle(id, h.ui.time);
    h.frame(&state);
    assert_eq!(h.ui.popped_out(), [id], "and out again with it");

    // At character select there are none.
    let lobby = GameState {
        in_world: false,
        ..in_world()
    };
    h.frame(&lobby);
    assert!(h.ui.popped_out().is_empty());
}

#[test]
fn a_held_button_keeps_the_pointer_and_leaving_the_window_lets_it_go() {
    let mut pane = Pane::default();
    let held = PopoutEvent::Button {
        button: 0,
        pressed: true,
    };
    pane.event(PopoutEvent::PointerMoved { x: 5.0, y: 6.0 }, 0);
    pane.event(held, 0);
    pane.event(PopoutEvent::PointerLeft, 0);
    assert_eq!(pane.input.mouse, (5.0, 6.0), "a drag keeps it");
    pane.input.next_frame();
    pane.event(PopoutEvent::Unfocused, 0);
    assert!(!pane.input.down[0] && pane.input.released[0]);
    pane.event(PopoutEvent::PointerLeft, 0);
    assert!(pane.input.mouse.0 < 0.0, "over nothing");
    pane.event(PopoutEvent::Wheel { notches: -2.0 }, 0);
    assert!((pane.input.wheel + 2.0).abs() < 1e-6);
}
