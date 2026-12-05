//! Panels popped out of the game's window into windows of their own, on the desktop or a second
//! monitor: which panels can be, the Pop Out and Dock buttons, each popped-out window's own input,
//! and what it shows. The window system's half is the window host's; the front end
//! ([`crate::runtime`]) carries between the two.
//!
//! A popped-out panel stays open: it is drawn on its own window instead of the game's, takes the
//! pointer there and none here, and goes back where it stood when its window closes.

use pyreal_client_contract::window::PopoutEvent;

use super::{WindowId, Windows};
use crate::draw::{DrawList, Rect};
use crate::options::StartScreen;
use crate::ui::game::GameState;
use crate::ui::input::InputFrame;
use crate::ui::kit::{self, Ctx};
use crate::ui::paint::Painter;
use crate::ui::{surface, HorizonUi, Screen};

/// The panels that can be popped out. A panel belongs here once all it draws stands inside its
/// own body and it opens no list, menu or box over the game's window.
pub const POPPABLE: [WindowId; 2] = [WindowId::ClientMonitor, WindowId::Clients];

/// The room under a poppable panel's contents its Pop Out or Dock button stands in, in layout
/// units.
pub const FOOT: f32 = 40.0;

/// What a popped-out window adds round its panel's contents, top and bottom together, in layout
/// units.
const FRAME: f32 = 20.0;

/// Where a pointer that is not over a popped-out window stands.
const NOWHERE: (f32, f32) = (-1.0e6, -1.0e6);

/// The name the window host knows popped-out panel `id`'s window by.
#[must_use]
pub fn host_id(id: WindowId) -> Option<u32> {
    POPPABLE
        .iter()
        .position(|w| *w == id)
        .and_then(|n| u32::try_from(n).ok())
}

/// The panel the window host's `n` is.
#[must_use]
pub fn panel_of(n: u32) -> Option<WindowId> {
    POPPABLE.get(usize::try_from(n).ok()?).copied()
}

/// The size popped-out panel `id`'s window opens at, in layout units: its panel's in the game,
/// less the title bar the window system draws.
#[must_use]
pub fn size(id: WindowId) -> (f32, f32) {
    let ((w, h), _) = id.geometry();
    (w, h - kit::BODY_TOP + FRAME + FOOT)
}

/// `body`'s contents and, under them, the room its button stands in.
#[must_use]
pub fn split_foot(body: Rect, k: f32) -> (Rect, Rect) {
    let foot = (FOOT * k).min(body.h);
    let content = Rect::new(body.x, body.y, body.w, body.h - foot);
    (content, Rect::new(body.x, content.bottom(), body.w, foot))
}

/// The Pop Out or Dock button in the room `foot`.
#[must_use]
pub fn foot_button(foot: Rect, k: f32) -> Rect {
    Rect::new(
        foot.right() - 120.0 * k,
        foot.y + 5.0 * k,
        110.0 * k,
        30.0 * k,
    )
}

impl Windows {
    /// Whether panel `id` is one the player can pop out here.
    #[must_use]
    pub fn can_pop_out(&self, id: WindowId) -> bool {
        self.popouts_offered && POPPABLE.contains(&id)
    }

    /// Whether panel `id` is out in a window of its own, so the game's window neither draws it
    /// nor gives it the pointer or Escape.
    #[must_use]
    pub fn is_popped(&self, id: WindowId) -> bool {
        self.can_pop_out(id) && self.popped.contains(&id)
    }

    /// Pop panel `id` out into a window of its own, where the player can.
    pub fn pop_out(&mut self, id: WindowId) {
        if self.can_pop_out(id) {
            self.popped.insert(id);
            let mut s = self.state(id);
            s.grab = None;
            self.set_state(id, s);
        }
    }

    /// Put panel `id` back in the game's window, over the others.
    pub fn dock(&mut self, id: WindowId) {
        if self.popped.remove(&id) {
            self.order.retain(|w| *w != id);
            self.order.push(id);
        }
    }

    /// The open panels that are out in windows of their own.
    #[must_use]
    pub fn popped_open(&self) -> Vec<WindowId> {
        POPPABLE
            .into_iter()
            .filter(|id| {
                self.is_popped(*id) && self.is_open(*id) && !self.retail_hidden.contains(id)
            })
            .collect()
    }

    /// Popped-out panel `id` on its own window, which is the painter's whole screen: the skin's
    /// panel behind, its contents, and Dock under them.
    fn popped_panel(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        state: &GameState,
        id: WindowId,
    ) {
        let k = p.scale;
        let all = Rect::new(0.0, 0.0, p.screen.0, p.screen.1);
        p.surface();
        ctx.input.surface = surface::window(id, 0);
        ctx.input.occluders.clear();
        kit::panel(p, all, 1.0);
        let (l, t, r, b) = kit::panel_inset(p);
        let body = Rect::new(l, t, (all.w - l - r).max(0.0), (all.h - t - b).max(0.0));
        let (content, foot) = split_foot(body, k);
        // The tooltip the game's window showed is its own.
        let theirs = self.tip.take();
        match id {
            WindowId::ClientMonitor => self.client_monitor_window(p, ctx, state, content),
            WindowId::Clients => self.clients_window(p, ctx, content),
            _ => {}
        }
        let button = foot_button(foot, k);
        self.popout_buttons.insert(id, button);
        if kit::button(p, ctx, button, "Dock", true) {
            self.dock(id);
        }
        if let Some((title, lines)) = std::mem::replace(&mut self.tip, theirs) {
            kit::tooltip(p, ctx, &title, &lines);
        }
    }
}

impl HorizonUi {
    /// The panels to be shown in windows of their own now: in the world only.
    #[must_use]
    pub fn popped_out(&self) -> Vec<WindowId> {
        if self.screen == Screen::Game {
            self.windows.popped_open()
        } else {
            Vec::new()
        }
    }

    /// Draw popped-out panel `id` into `pane`'s list, for its window `size` pixels big at layout
    /// scale `scale`, from the state of the game. After [`Self::frame`], in the same frame.
    pub fn popout_frame(
        &mut self,
        pane: &mut Pane,
        (size, scale): ((f32, f32), f32),
        dt: f64,
        state: &GameState,
        id: WindowId,
    ) {
        pane.list.clear();
        let preview;
        // With no server to reach, the sample player, as the game screen shows.
        let state = if self.options.screen == StartScreen::Game && state.host.is_empty() {
            preview = self.preview_state();
            &preview
        } else {
            state
        };
        let art = std::sync::Arc::clone(&self.art);
        let mut p = Painter {
            list: &mut pane.list,
            art: &art,
            scale,
            screen: size,
            fade: 1.0,
        };
        // A drag begins and ends within one window.
        let mut drag = None;
        let mut ctx = Ctx {
            kit: pyreal_ui_kit::widgets::Ctx {
                time: self.time,
                dt,
                input: &mut pane.input,
                colours: &self.colours,
                hot: false,
            },
            drag: &mut drag,
            drops: Vec::new(),
            magic: Vec::new(),
            airborne: false,
            pad_family: self.pad_family,
        };
        self.windows.popped_panel(&mut p, &mut ctx, state, id);
        pane.input.next_frame();
    }
}

/// One popped-out window's own share of the interface: its input and its picture's list.
#[derive(Debug)]
pub struct Pane {
    pub input: InputFrame,
    pub list: DrawList,
}

impl Default for Pane {
    fn default() -> Self {
        Self {
            input: InputFrame {
                mouse: NOWHERE,
                ..InputFrame::default()
            },
            list: DrawList::default(),
        }
    }
}

impl Pane {
    /// What the player did to the window, at `time_ms`, into the next frame's input. `true` when
    /// the window was asked to close.
    pub fn event(&mut self, event: PopoutEvent, time_ms: u32) -> bool {
        let f = &mut self.input;
        match event {
            PopoutEvent::CloseRequested => return true,
            PopoutEvent::PointerMoved { x, y } => {
                #[allow(clippy::cast_possible_truncation)]
                // LINT-OK: a point in a window, a few thousand pixels at most.
                {
                    f.mouse = (x as f32, y as f32);
                }
            }
            // A button held keeps the pointer where it was last, for the drag.
            PopoutEvent::PointerLeft => {
                if !f.down.contains(&true) {
                    f.mouse = NOWHERE;
                }
            }
            PopoutEvent::Button { button, pressed } => {
                let i = usize::from(button.min(2));
                f.down[i] = pressed;
                if pressed {
                    f.pressed[i] = true;
                    if i == 0 {
                        f.note_left_press(time_ms);
                    }
                } else {
                    f.released[i] = true;
                }
            }
            PopoutEvent::Wheel { notches } => f.wheel += notches,
            PopoutEvent::Unfocused => {
                for i in 0..3 {
                    if f.down[i] {
                        f.down[i] = false;
                        f.released[i] = true;
                    }
                }
            }
        }
        false
    }
}
