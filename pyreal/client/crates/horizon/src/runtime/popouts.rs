//! The popped-out panels' windows carried between the interface and the window host: what the
//! player did to each into its panel's input, each panel drawn for its window, and what windows
//! there are to be and what they show ([`crate::ui::panels::popout`]).

use std::collections::BTreeMap;

use pyreal_client_contract::overlay::PopoutPicture;
use pyreal_client_contract::window::{PopoutEvent, PopoutRequest, PopoutWindow};
use pyreal_client_runtime::present::Presentation as _;
use pyreal_client_runtime::shell::Shell;

use super::{Cx, HorizonFrontEnd};
use crate::ui::game::GameState;
use crate::ui::panels::{popout, WindowId};

/// Each popped-out panel's own input and draw list, while it is out.
pub(super) type Panes = BTreeMap<WindowId, popout::Pane>;

/// The window the host has for popped-out panel `id`, if it has opened it.
fn hosted(windows: &[PopoutWindow], id: WindowId) -> Option<&PopoutWindow> {
    let n = popout::host_id(id)?;
    windows.iter().find(|w| w.id == n)
}

/// A size in pixels as the interface draws in it.
#[allow(clippy::cast_precision_loss)] // window pixels
fn pixels(size: (u32, u32)) -> (f32, f32) {
    (size.0 as f32, size.1 as f32)
}

impl HorizonFrontEnd {
    /// Before the interface's frame, at `time_ms`: whether panels can be popped out here, and what
    /// the player did to the popped-out windows.
    pub(super) fn popout_input<S: Shell>(&mut self, cx: &mut Cx<'_, S>, time_ms: u32) {
        self.ui.popouts_offered = cx.popouts_offered();
        for (n, event) in cx.take_popout_events() {
            let Some(id) = popout::panel_of(n) else {
                continue;
            };
            let close = match self.popouts.get_mut(&id) {
                Some(pane) => pane.event(event, time_ms),
                None => event == PopoutEvent::CloseRequested,
            };
            if close {
                self.ui.windows.dock(id);
            }
        }
    }

    /// After the interface's frame: each popped-out panel drawn for its window.
    pub(super) fn popout_frames<S: Shell>(
        &mut self,
        cx: &mut Cx<'_, S>,
        dt: f64,
        state: &GameState,
    ) {
        let wanted = self.ui.popped_out();
        self.popouts.retain(|id, _| wanted.contains(id));
        if wanted.is_empty() {
            return;
        }
        let scale = self.ui.layout_scale(pixels(cx.present().size()));
        let windows = cx.popouts();
        for id in wanted {
            let pane = self.popouts.entry(id).or_default();
            let Some(w) = hosted(&windows, id) else {
                continue;
            };
            if w.size.0 == 0 || w.size.1 == 0 {
                continue;
            }
            #[allow(clippy::cast_possible_truncation)]
            // LINT-OK: a ratio of two monitors' scales.
            let scale = scale * w.pixels_per_unit as f32;
            self.ui
                .popout_frame(pane, (pixels(w.size), scale), dt, state, id);
        }
    }

    /// Once the game window's picture is composed: the windows there are to be, and the picture
    /// of each one open.
    pub(super) fn popout_pictures<S: Shell>(&mut self, cx: &mut Cx<'_, S>) {
        if !cx.popouts_offered() {
            return;
        }
        let scale = self.ui.layout_scale(pixels(cx.present().size()));
        let windows = cx.popouts();
        let art = std::sync::Arc::clone(&self.ui.art);
        let mut wanted = Vec::new();
        let mut pictures = Vec::new();
        for (id, pane) in &self.popouts {
            let Some(n) = popout::host_id(*id) else {
                continue;
            };
            let (w, h) = popout::size(*id);
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            // LINT-OK: a panel's size in pixels, positive and small.
            let size = (
                (w * scale).round().max(1.0) as u32,
                (h * scale).round().max(1.0) as u32,
            );
            wanted.push(PopoutRequest {
                id: n,
                title: format!("{} \u{2014} Pyreal", id.title()),
                size,
            });
            if let Some(window) = hosted(&windows, *id) {
                let items =
                    self.overlay
                        .compose_popout(cx.present_mut(), &art, &pane.list, window.size);
                pictures.push(PopoutPicture {
                    window: *window,
                    items,
                });
            }
        }
        cx.set_popouts(&wanted, pictures);
    }

    /// Close every popped-out window, as the interface is let go of.
    pub fn close_popouts<S: Shell>(&mut self, cx: &mut Cx<'_, S>) {
        self.popouts.clear();
        if cx.popouts_offered() {
            cx.set_popouts(&[], Vec::new());
        }
    }
}
