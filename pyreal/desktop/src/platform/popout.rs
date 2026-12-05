//! Popped-out windows: further windows on the desktop beside the game's, each showing one panel of
//! the interface. They are made and closed as the client asks ([`WindowHost::set_popouts`]), and
//! what the player does in them is queued by popped-out window, apart from the game window's
//! events: one of theirs, a close above all, is never read as the game's.
//!
//! A window is made while the event loop runs, which is the only time one can be; it is made
//! hidden and shown on a later drain, once there has been a frame to draw on it.
//!
//! [`WindowHost::set_popouts`]: pyreal_client_runtime::platform::window::WindowHost::set_popouts

use std::collections::{BTreeMap, BTreeSet};

use pyreal_client_contract::window::{PopoutEvent, PopoutRequest, PopoutWindow};
use pyreal_input::host::HostEvent;
use pyreal_input::keys::MouseButton;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowButtons};

use super::window::{kept_from_physical, kept_to_position};

/// Whether this build offers popped-out windows: on Windows. The one place another system is
/// added once its windows have been tried (`docs/UNDOCKED_WINDOWS.md`).
pub(super) const OFFERED: bool = cfg!(windows);

/// Places are kept in points on a Mac, whose screens of different scales share one desktop only
/// in points; in pixels elsewhere ([`kept_from_physical`]).
const PLACES_IN_POINTS: bool = cfg!(target_os = "macos");

/// How far down and right of the game window's corner the first window opens, in the units places
/// are kept in, and how much further each next panel's does.
const OFFSET: i32 = 80;
const STEP: i32 = 40;

/// The window pixels one of the game window's units takes on a popped-out window: that window's
/// monitor's scale over the game window's, times the game window's own pixels to its unit.
fn pixels_per_unit(scale: f64, main_scale: f64, main_pixels_per_unit: f64) -> f64 {
    if main_scale > 0.0 {
        scale / main_scale * main_pixels_per_unit
    } else {
        main_pixels_per_unit
    }
}

/// The size in window pixels of a window asked for `size` in the game window's units.
fn pixel_size(size: (u32, u32), per_unit: f64) -> (u32, u32) {
    let pixels = |v: u32| {
        let px = (f64::from(v) * per_unit).round().clamp(1.0, 16_384.0);
        // In range by the clamp.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let px = px as u32;
        px
    };
    (pixels(size.0), pixels(size.1))
}

/// What a popped-out window's host event says to its panel, if anything. Keys are not passed on.
fn popout_event(event: &HostEvent) -> Option<PopoutEvent> {
    Some(match *event {
        HostEvent::CloseRequested => PopoutEvent::CloseRequested,
        HostEvent::CursorMoved { x, y } => PopoutEvent::PointerMoved { x, y },
        HostEvent::CursorLeft => PopoutEvent::PointerLeft,
        HostEvent::MouseInput { button, pressed } => PopoutEvent::Button {
            button: match button {
                MouseButton::Left => 0,
                MouseButton::Right => 1,
                MouseButton::Middle => 2,
                _ => return None,
            },
            pressed,
        },
        HostEvent::MouseWheel { notches } => PopoutEvent::Wheel { notches },
        HostEvent::Focused(false) => PopoutEvent::Unfocused,
        _ => return None,
    })
}

/// `event` onto `queue`, a pointer's move replacing the same window's move right before it.
fn queue_event(queue: &mut Vec<(u32, PopoutEvent)>, id: u32, event: PopoutEvent) {
    if let (
        PopoutEvent::PointerMoved { .. },
        Some((last, held @ PopoutEvent::PointerMoved { .. })),
    ) = (event, queue.last_mut())
    {
        if *last == id {
            *held = event;
            return;
        }
    }
    queue.push((id, event));
}

/// Where `window` stands, in the units places are kept in.
fn kept_place(window: &Window) -> Option<(i32, i32)> {
    let at = window.outer_position().ok()?;
    Some(kept_from_physical(
        (at.x, at.y),
        window.scale_factor(),
        PLACES_IN_POINTS,
    ))
}

/// A window made.
#[derive(Debug)]
struct Open {
    id: u32,
    window: Window,
    title: String,
    /// The size last asked of the window system, in window pixels.
    asked: (u32, u32),
    shown: bool,
}

/// The popped-out windows.
#[derive(Debug, Default)]
pub(super) struct Popouts {
    /// What the client last asked for.
    wanted: Vec<PopoutRequest>,
    open: Vec<Open>,
    /// Asked for and refused by the window system: not tried again until no longer asked for.
    failed: BTreeSet<u32>,
    /// Where each was last left, for this run ([`PLACES_IN_POINTS`]).
    places: BTreeMap<u32, (i32, i32)>,
    events: Vec<(u32, PopoutEvent)>,
    /// Whether there has been a popped-out window this run.
    used: bool,
}

impl Popouts {
    /// Whether a window asked for is still to be made.
    pub(super) fn to_make(&self) -> bool {
        self.wanted
            .iter()
            .any(|w| !self.failed.contains(&w.id) && self.open.iter().all(|o| o.id != w.id))
    }

    /// The windows there are to be from now on. One no longer asked for is closed now (its
    /// surface is gone already); one asked for anew is made by the next drain ([`Self::make`]).
    pub(super) fn want(&mut self, wanted: &[PopoutRequest], main: &Window, per_unit: f64) {
        self.wanted = wanted.to_vec();
        let asked = |id: u32| wanted.iter().any(|w| w.id == id);
        self.failed.retain(|id| asked(*id));
        self.events.retain(|(id, _)| asked(*id));
        let places = &mut self.places;
        self.open.retain(|o| {
            let keep = asked(o.id);
            if !keep && o.window.is_minimized() != Some(true) {
                if let Some(at) = kept_place(&o.window) {
                    places.insert(o.id, at);
                }
            }
            keep
        });
        for o in &mut self.open {
            let Some(want) = wanted.iter().find(|w| w.id == o.id) else {
                continue;
            };
            if o.title != want.title {
                o.window.set_title(&want.title);
                o.title.clone_from(&want.title);
            }
            let scale = o.window.scale_factor();
            let size = pixel_size(
                want.size,
                pixels_per_unit(scale, main.scale_factor(), per_unit),
            );
            if o.asked != size {
                o.asked = size;
                let _ = o
                    .window
                    .request_inner_size(PhysicalSize::new(size.0, size.1));
            }
        }
    }

    /// Make each window asked for and not yet there, answering those made. One the window system
    /// refuses is answered as closed, which docks its panel.
    pub(super) fn make(
        &mut self,
        event_loop: &ActiveEventLoop,
        main: &Window,
        per_unit: f64,
    ) -> Vec<&Window> {
        let before = self.open.len();
        for want in &self.wanted {
            if self.failed.contains(&want.id) || self.open.iter().any(|o| o.id == want.id) {
                continue;
            }
            // At the game window's monitor's scale until the window says its own.
            let size = pixel_size(want.size, per_unit);
            let mut attributes = Window::default_attributes()
                .with_title(want.title.clone())
                .with_inner_size(PhysicalSize::new(size.0, size.1))
                .with_resizable(false)
                .with_enabled_buttons(WindowButtons::CLOSE | WindowButtons::MINIMIZE)
                .with_visible(false);
            let place = self.places.get(&want.id).copied().or_else(|| {
                let at = kept_place(main)?;
                let offset = OFFSET + STEP * i32::try_from(want.id).unwrap_or(0);
                Some((at.0 + offset, at.1 + offset))
            });
            if let Some(place) = place {
                attributes = attributes.with_position(kept_to_position(place, PLACES_IN_POINTS));
            }
            match event_loop.create_window(attributes) {
                Ok(window) => {
                    let own = pixel_size(
                        want.size,
                        pixels_per_unit(window.scale_factor(), main.scale_factor(), per_unit),
                    );
                    // A Mac reads the size asked for at its main screen's scale, which need not
                    // be the window's.
                    let have = window.inner_size();
                    if own != (have.width, have.height) {
                        let _ = window.request_inner_size(PhysicalSize::new(own.0, own.1));
                    }
                    tracing::info!("popped-out window {}: {:?}, {own:?}", want.id, want.title);
                    self.used = true;
                    self.open.push(Open {
                        id: want.id,
                        window,
                        title: want.title.clone(),
                        asked: own,
                        shown: false,
                    });
                }
                Err(e) => {
                    tracing::warn!("popped-out window {} could not be made: {e}", want.id);
                    self.failed.insert(want.id);
                    self.events.push((want.id, PopoutEvent::CloseRequested));
                }
            }
        }
        self.open[before..].iter().map(|o| &o.window).collect()
    }

    /// Show the windows made before the drain about to run: the client has had a frame to draw on
    /// them.
    pub(super) fn show_made(&mut self) {
        for o in self.open.iter_mut().filter(|o| !o.shown) {
            o.window.set_visible(true);
            o.shown = true;
        }
    }

    /// The windows there are, as the client draws on them.
    pub(super) fn list(&self, main: &Window, per_unit: f64) -> Vec<PopoutWindow> {
        self.open
            .iter()
            .filter_map(|o| {
                let handles = super::window::window_handles(&o.window)
                    .map_err(|e| tracing::warn!("popped-out window {}: {e}", o.id))
                    .ok()?;
                // A minimised window has nothing to draw; a Mac goes on saying its size.
                let size = if o.window.is_minimized() == Some(true) {
                    PhysicalSize::new(0, 0)
                } else {
                    o.window.inner_size()
                };
                Some(PopoutWindow {
                    id: o.id,
                    handles,
                    size: (size.width, size.height),
                    pixels_per_unit: pixels_per_unit(
                        o.window.scale_factor(),
                        main.scale_factor(),
                        per_unit,
                    ),
                    shown: o.shown,
                })
            })
            .collect()
    }

    /// An event of a window that is not the game's: queued for its panel if it is one of these.
    pub(super) fn event(&mut self, window: winit::window::WindowId, event: &WindowEvent) {
        let Some(id) = self
            .open
            .iter()
            .find(|o| o.window.id() == window)
            .map(|o| o.id)
        else {
            return;
        };
        // Keys are left alone: translating one for the game keeps state of the game window's.
        if matches!(
            event,
            WindowEvent::KeyboardInput { .. } | WindowEvent::ModifiersChanged(_)
        ) {
            return;
        }
        if let Some(event) = super::window::host_event(event)
            .as_ref()
            .and_then(popout_event)
        {
            queue_event(&mut self.events, id, event);
        }
    }

    /// What the player did to the windows since last asked.
    pub(super) fn take_events(&mut self) -> Vec<(u32, PopoutEvent)> {
        std::mem::take(&mut self.events)
    }

    /// The events waiting to be taken.
    pub(super) fn waiting(&self) -> &[(u32, PopoutEvent)] {
        &self.events
    }

    /// Whether one of the windows is the active one.
    pub(super) fn focused(&self) -> bool {
        self.open.iter().any(|o| o.window.has_focus())
    }

    /// Whether there has been a popped-out window this run.
    pub(super) const fn used(&self) -> bool {
        self.used
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_on_a_denser_monitor_is_as_large_to_the_eye() {
        // The same monitor: the game window's own units.
        assert!((pixels_per_unit(1.0, 1.0, 1.0) - 1.0).abs() < 1e-9);
        // A 200% monitor beside a 100% game window, and the other way about.
        assert_eq!(
            pixel_size((400, 300), pixels_per_unit(2.0, 1.0, 1.0)),
            (800, 600)
        );
        assert_eq!(
            pixel_size((400, 300), pixels_per_unit(1.0, 1.5, 1.0)),
            (267, 200)
        );
        // A game window whose unit is two of its pixels, beside one of the same scale.
        assert_eq!(
            pixel_size((400, 300), pixels_per_unit(2.0, 2.0, 2.0)),
            (800, 600)
        );
        assert_eq!(pixel_size((0, 0), 1.0), (1, 1), "never nothing");
    }

    #[test]
    fn only_the_pointer_the_buttons_the_wheel_and_a_close_reach_a_popped_out_panel() {
        assert_eq!(
            popout_event(&HostEvent::CloseRequested),
            Some(PopoutEvent::CloseRequested)
        );
        assert_eq!(
            popout_event(&HostEvent::MouseInput {
                button: MouseButton::Right,
                pressed: true
            }),
            Some(PopoutEvent::Button {
                button: 1,
                pressed: true
            })
        );
        assert_eq!(
            popout_event(&HostEvent::Focused(false)),
            Some(PopoutEvent::Unfocused)
        );
        assert_eq!(popout_event(&HostEvent::Focused(true)), None);
        assert_eq!(popout_event(&HostEvent::Destroyed), None);
        assert_eq!(
            popout_event(&HostEvent::Resized {
                width: 1,
                height: 1
            }),
            None
        );
    }

    #[test]
    fn a_run_of_pointer_moves_is_one_and_a_press_keeps_its_place() {
        let at = |x| PopoutEvent::PointerMoved { x, y: 0.0 };
        let press = PopoutEvent::Button {
            button: 0,
            pressed: true,
        };
        let mut queue = Vec::new();
        for (id, e) in [
            (0, at(1.0)),
            (0, at(2.0)),
            (1, at(3.0)),
            (1, press),
            (1, at(4.0)),
        ] {
            queue_event(&mut queue, id, e);
        }
        assert_eq!(
            queue,
            [(0, at(2.0)), (1, at(3.0)), (1, press), (1, at(4.0))]
        );
    }
}
