//! The RynthAi window: RynthAi's dashboard ([`pyreal_rynthai_panel`]) as one of the interface's
//! windows, beside the Automation window, over the same run controller.
//!
//! The panel draws and says what the player pressed; this file is its host. It fills the panel's
//! [`View`] from the Automation window's view and the game, and turns its [`Request`]s into the
//! Automation window's requests, the windows it opens and the settings it changes. What the
//! panel has a control for and Pyreal has nothing behind is left out of the view, so the panel
//! greys it and says so.

use pyreal_plugin_api::BotFeature;
use pyreal_rynthai_panel as panel;

use panel::{FileKind, FileRow, Key, NavKind, Request, Run, Setting, Stance, Switch, View, Window};

use super::automation::{
    AutomationRequest, CombatRequest, HuntAsk, LootAsk, MetaRequest, RunState, Tab,
};
use super::{WindowId, Windows};
use crate::draw::Rect;
use crate::ui::game::GameState;
use crate::ui::kit::Ctx;
use crate::ui::paint::Painter;
use crate::ui::Outcome;

/// Metres in a yard: the panel speaks RynthAi's yards, the Automation window metres.
const METRES_PER_YARD: f32 = 0.9144;

/// The window's state between frames.
#[derive(Debug, Default)]
pub struct RynthAiWindow {
    pub state: panel::State,
    /// The window's size in layout units, as its panel and drawers want it: [`Windows::geometry_of`].
    pub size: Option<(f32, f32)>,
    /// When the client and the run came up, on the interface's clock.
    started: Option<f64>,
    run_since: Option<f64>,
    /// The view last shown, for tests.
    pub view: View,
    /// The panel's file, once read: [`RynthAiWindow::load_from`].
    path: Option<std::path::PathBuf>,
    /// The panel's hot reload: the watch on its library and the library in use, once looked
    /// for. Only with the `hot-reload` feature.
    #[cfg(feature = "hot-reload")]
    hot: Option<Option<pyreal_rynthai_hot::HotPanel>>,
}

/// Whether the dashboard stands in the interface's own window frame, with its title bar. It
/// doesn't: it is RynthAi's compact panel on its own ground, moved by its header, closed by its
/// X, as RynthAi draws it. Set this to `true` for the standard frame round it; nothing else needs
/// to change.
pub const FRAMED: bool = false;

/// The panel's file in the settings folder.
pub const FILE: &str = "rynthai-panel.txt";

impl RynthAiWindow {
    /// Reads the panel's prefs from the settings folder `dir`, once.
    pub fn load_from(&mut self, dir: Option<&std::path::Path>) {
        let Some(dir) = dir else {
            return;
        };
        if self.path.is_some() {
            return;
        }
        let path = dir.join(FILE);
        if let Ok(text) = std::fs::read_to_string(&path) {
            self.state.prefs = panel::Prefs::from_text(&text);
        }
        self.path = Some(path);
    }

    /// Writes the panel's prefs back, where they were read from.
    fn save(&self) {
        if let Some(path) = &self.path {
            if let Err(e) = std::fs::write(path, self.state.prefs.to_text()) {
                tracing::warn!("the RynthAi panel's settings weren't saved: {e}");
            }
        }
    }
}

/// Where a panel window opens in the interface: the window, and the Automation tab it shows.
const fn place(w: Window) -> Option<(WindowId, Option<Tab>)> {
    Some(match w {
        Window::Monsters | Window::Routes => (WindowId::Automation, Some(Tab::AutoCombat)),
        Window::Buffing | Window::LootRules => (WindowId::Automation, Some(Tab::PlayAssistance)),
        Window::Meta => (WindowId::Automation, Some(Tab::Metas)),
        Window::CommandButtons => (WindowId::Automation, Some(Tab::CommandButtons)),
        Window::TradeShop => (WindowId::Automation, Some(Tab::Shop)),
        Window::Automation => (WindowId::Automation, None),
        Window::Sorting => (WindowId::LootSorting, None),
        Window::Settings => (WindowId::Options, None),
        Window::DungeonMap | Window::WorldMap => (WindowId::Map, None),
        Window::Inventory => (WindowId::Inventory, None),
        Window::Character | Window::Skills => (WindowId::Character, None),
        Window::Spells => (WindowId::Actions, None),
        Window::Quests => (WindowId::Journal, None),
        Window::Fellowship => (WindowId::Social, None),
        Window::ReportProblem => (WindowId::BugReport, None),
        Window::Plugins | Window::ItemCounts | Window::Characters => return None,
    })
}

const ALL_WINDOWS: [Window; 22] = [
    Window::Monsters,
    Window::Buffing,
    Window::Routes,
    Window::LootRules,
    Window::Meta,
    Window::Sorting,
    Window::Settings,
    Window::DungeonMap,
    Window::WorldMap,
    Window::Inventory,
    Window::Character,
    Window::Plugins,
    Window::Spells,
    Window::Quests,
    Window::Fellowship,
    Window::Skills,
    Window::ItemCounts,
    Window::Characters,
    Window::ReportProblem,
    Window::CommandButtons,
    Window::TradeShop,
    Window::Automation,
];

/// The feature behind each of the panel's keys that has one.
const fn feature(key: Key) -> Option<BotFeature> {
    Some(match key {
        Key::Combat => BotFeature::Combat,
        Key::Buffing => BotFeature::SelfBuff,
        Key::Navigation => BotFeature::CombatRoute,
        Key::Looting => BotFeature::Loot,
        Key::Hunt => BotFeature::CombatRoam,
        Key::Meta | Key::Sort | Key::Patrol => return None,
    })
}

/// The activities, by the activity ids RynthAi's line knows, in the order the turn goes to them.
const ACTIVITIES: [(BotFeature, &str); 8] = [
    (BotFeature::Vitals, "auto-heal"),
    (BotFeature::Combat, "auto-combat"),
    (BotFeature::Loot, "auto-loot"),
    (BotFeature::SelfBuff, "auto-buff"),
    (BotFeature::CombatRoute, "hunt-route"),
    (BotFeature::CombatRoam, "hunt-area"),
    (BotFeature::Follow, "follow"),
    (BotFeature::VendorTrip, "auto-sell"),
];

/// Where the dashboard itself lies in its window, in screen pixels from the window's top left
/// corner, as last drawn: `(x, y, width, height)`. Its drawers lie round it. Before it is first
/// drawn, nothing.
#[must_use]
pub fn keep(state: &panel::State) -> Option<(f32, f32, f32, f32)> {
    let (w, h) = state.dash_size;
    (w > 0.0 && h > 0.0).then_some((state.dash_left, 0.0, w, h))
}

/// What a look at the rebuilt panel came to, said in the chat as a line of the client's own.
#[cfg(feature = "hot-reload")]
fn hot_note(message: Option<&str>, out: &mut Outcome) {
    if let Some(m) = message {
        out.requests
            .push(pyreal_client_contract::UiRequest::DisplayChatText {
                feedback: pyreal_client_contract::feedback::Feedback::LOCAL,
                channel: pyreal_client_model::chat::text_type::DEFAULT,
                text: format!("RynthAi: {m}"),
            });
    }
}

/// The dashboard's own window, bare: no frame and no title bar, only its place on the screen. It
/// moves while its grab holds (taken by the panel's header), fades in as the interface's windows
/// do, and is a surface and a layer of the pad's focus as they are.
///
/// The dashboard itself (`keep`, [`keep`]) stays on the screen; a drawer may reach past its edge,
/// so opening one never moves the dashboard. `saved` is where the dashboard was left.
pub(super) fn bare_window(
    p: &mut Painter<'_>,
    ctx: &mut Ctx<'_>,
    s: &mut pyreal_ui_kit::widgets::WindowState,
    size: (f32, f32),
    default_pos: (f32, f32),
    saved: Option<(i32, i32)>,
    keep: Option<(f32, f32, f32, f32)>,
) -> pyreal_ui_kit::widgets::WindowOut {
    p.surface();
    let k = p.scale;
    let (w, h) = (size.0 * k, size.1 * k);
    let (kx, ky, kw, kh) = keep.unwrap_or((0.0, 0.0, w, h));
    #[allow(clippy::cast_precision_loss)]
    // LINT-OK: a place on the screen.
    let saved = saved.map(|(x, y)| (x as f32 - kx, y as f32 - ky));
    let (mut x, mut y) = s.pos.or(saved).unwrap_or(default_pos);
    if let Some((gx, gy)) = s.grab {
        if ctx.input.down[0] {
            x = ctx.input.mouse.0 - gx;
            y = ctx.input.mouse.1 - gy;
            ctx.input.captured = true;
        } else {
            s.grab = None;
        }
    }
    // Whatever the scale, the dashboard stays on the screen.
    x = if kw < p.screen.0 {
        x.clamp(-kx, p.screen.0 - kw - kx)
    } else {
        -kx
    };
    y = if kh < p.screen.1 {
        y.clamp(-ky, p.screen.1 - kh - ky)
    } else {
        -ky
    };
    s.pos = Some((x, y));
    let rect = Rect::new(x, y, w, h);
    ctx.input
        .nav
        .layer(rect, "RynthAi", pyreal_ui_kit::nav::PanelKind::Window);
    pyreal_ui_kit::widgets::WindowOut {
        body: rect,
        rect,
        closed: false,
        minimize: false,
        pop_out: false,
        pop_out_at: None,
    }
}

impl Windows {
    /// What the panel is shown this frame.
    fn rynthai_view(&mut self, state: &GameState, now: f64) -> View {
        let started = *self.rynthai.started.get_or_insert(now);
        let a = &self.automation.view;
        let on = |f: BotFeature| a.features.get(&f).is_some_and(|v| v.on);
        let switch = |f: BotFeature| -> Switch {
            let g = super::automation::feature_gate(state, &a.gate_context, f);
            let held = a
                .features
                .get(&f)
                .and_then(|v| v.held.then(|| v.holder.clone()));
            Switch {
                on: on(f),
                not: if g.is_refused() {
                    g.sentence()
                        .or_else(|| Some("This world doesn't allow it.".to_owned()))
                } else {
                    held.map(|h| {
                        format!(
                            "{} runs it: it is held until that lets go.",
                            h.unwrap_or_else(|| "A plugin".to_owned())
                        )
                    })
                },
            }
        };
        let run = match a.run {
            RunState::Off => Run::Off,
            RunState::Running => Run::Running,
            RunState::HeldByControls | RunState::HeldAway => Run::Held,
            RunState::Paused => Run::Paused,
            RunState::Stopped => Run::Stopped,
        };
        if run.runs() {
            self.rynthai.run_since.get_or_insert(now);
        } else {
            self.rynthai.run_since = None;
        }
        let acting = ACTIVITIES.iter().find_map(|(f, id)| {
            let v = a.features.get(f)?;
            let doing = v.doing.clone().filter(|d| v.on && !d.trim().is_empty())?;
            Some(((*id).to_owned(), Some(doing)))
        });
        let metas = a.metas.as_ref();
        let meta_state = metas
            .and_then(|m| m.states.iter().find(|s| s.now).map(|s| s.name.clone()))
            .unwrap_or_else(|| "Default".to_owned());
        let meta = metas.map_or_else(
            || Switch::not("No character in the world."),
            |m| Switch {
                on: m.on,
                not: m
                    .chosen
                    .is_none()
                    .then(|| "No meta is chosen: pick one in Loaded files.".to_owned()),
            },
        );
        let hunt = &a.combat.hunt;
        let route_line = hunt.route_line.to_lowercase();
        let nav_kind = if on(BotFeature::CombatRoute) {
            if route_line.contains("back and forth") {
                NavKind::Linear
            } else if route_line.contains("once") {
                NavKind::Once
            } else {
                NavKind::Circular
            }
        } else if on(BotFeature::Follow) {
            NavKind::Follow
        } else if on(BotFeature::CombatRoam) {
            NavKind::Hunt
        } else {
            NavKind::None
        };
        let stance = match state.combat_mode {
            4 => Stance::Missile,
            8 => Stance::Magic,
            _ => Stance::Melee,
        };
        let has: Vec<Window> = ALL_WINDOWS
            .into_iter()
            .filter(|w| place(*w).is_some_and(|(id, _)| self.offers(id)))
            .collect();
        let open: Vec<Window> = ALL_WINDOWS
            .into_iter()
            .filter(|w| {
                place(*w).is_some_and(|(id, tab)| {
                    self.is_open(id) && tab.is_none_or(|t| self.automation.tab == t)
                })
            })
            .collect();
        let mut files = Vec::new();
        if let Some(l) = &a.loot {
            files.push((
                FileKind::Loot,
                FileRow {
                    items: l.profiles.clone(),
                    chosen: l
                        .profile
                        .as_ref()
                        .and_then(|p| l.profiles.iter().position(|x| x == p)),
                    not: None,
                    folder: false,
                    reload: false,
                },
            ));
        }
        if let Some(m) = metas {
            files.push((
                FileKind::Meta,
                FileRow {
                    items: m.files.iter().map(|(f, _, _)| f.clone()).collect(),
                    chosen: m
                        .chosen
                        .as_ref()
                        .and_then(|c| m.files.iter().position(|(f, _, _)| f == c)),
                    not: None,
                    folder: m.folder.is_some(),
                    reload: true,
                },
            ));
        }
        if state.in_world {
            files.push((
                FileKind::Nav,
                FileRow {
                    items: hunt.routes.clone(),
                    chosen: hunt.route,
                    not: hunt.meta_says.clone(),
                    folder: false,
                    reload: false,
                },
            ));
        }
        let mut settings = Vec::new();
        if let Some(l) = &a.loot {
            #[allow(clippy::cast_precision_loss)]
            // LINT-OK: a range in metres, well under f32's whole numbers.
            let metres = l.range as f32;
            settings.push((Setting::CorpseRange, metres / METRES_PER_YARD));
        }
        let rates = self.session_rates(state, now);
        let remote = panel::Remote {
            stats: rates.as_ref().map_or_else(Vec::new, |r| {
                use crate::ui::session_rates::short;
                let per = |v: Option<f64>| v.map_or_else(|| "--".to_owned(), short);
                #[allow(clippy::cast_precision_loss)]
                // LINT-OK: numbers shown.
                let lum5 = short(r.luminance_recent as f64);
                #[allow(clippy::cast_precision_loss)]
                // LINT-OK: numbers shown.
                let pass = short(r.shared_xp as f64);
                vec![
                    ("Time".to_owned(), panel::dash::clock(r.elapsed)),
                    ("XP/h".to_owned(), per(r.xp_per_hour)),
                    ("Lum/h".to_owned(), per(r.luminance_per_hour)),
                    ("Lum 5m".to_owned(), lum5),
                    ("Pass-up".to_owned(), pass),
                    ("Kills/h".to_owned(), per(r.kills_per_hour)),
                ]
            }),
            can_reset: rates.is_some(),
            target: state.target.as_ref().map(|t| (t.name.clone(), None)),
            pet: None,
        };
        let sort_refused = super::sort::refusal(state);
        View {
            in_world: state.in_world,
            run,
            run_not: match a.run {
                RunState::Off => Some("Nothing is on: turn a feature on with its key.".to_owned()),
                _ => None,
            },
            run_line: a.run_line.clone(),
            acting,
            combat: switch(BotFeature::Combat),
            buffing: switch(BotFeature::SelfBuff),
            navigation: switch(BotFeature::CombatRoute),
            looting: switch(BotFeature::Loot),
            meta,
            sort: Some(Switch {
                on: self.sort_loot,
                not: sort_refused,
            }),
            sorting: self.sorting_loot(state) && state.item_run.is_some(),
            hunt: switch(BotFeature::CombatRoam),
            patrol_start: Switch::not(
                "RynthAi's dungeon patrol isn't in Pyreal yet. The Hunt key's Roam an Area visits a dungeon's rooms.",
            ),
            stance,
            nav_kind,
            nav_priority: false,
            loot_priority: false,
            meta_loaded: metas.is_some_and(|m| m.chosen.is_some()),
            meta_state,
            open,
            has,
            version: format!("Pyreal {}", env!("CARGO_PKG_VERSION")),
            run_since: self.rynthai.run_since,
            client_since: started,
            files,
            settings,
            remote,
            patrol: panel::Patrol {
                dungeon: None,
                routes: hunt.routes.clone(),
            },
            selected: state.target.as_ref().map(|t| t.name.clone()),
        }
    }

    /// The RynthAi window's body.
    pub(super) fn rynthai_window(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        state: &GameState,
        body: Rect,
        out: &mut Outcome,
    ) {
        let view = self.rynthai_view(state, ctx.time);
        #[cfg(feature = "hot-reload")]
        let o = {
            let w = &mut self.rynthai;
            let hot = w
                .hot
                .get_or_insert_with(pyreal_rynthai_hot::HotPanel::from_env);
            match hot {
                Some(hot) => {
                    if hot.poll(ctx.time).is_some() {
                        hot_note(hot.message(), out);
                    }
                    hot.frame(p, ctx, body, &view, &mut w.state)
                }
                None => panel::frame(p, ctx, body, &view, &mut w.state),
            }
        };
        #[cfg(not(feature = "hot-reload"))]
        let o = panel::frame(p, ctx, body, &view, &mut self.rynthai.state);
        self.rynthai.view = view;
        if let Some((w, h)) = self.rynthai.state.body {
            self.rynthai.size = Some(if FRAMED {
                pyreal_ui_kit::widgets::window_size_for(p, (w, h))
            } else {
                (w, h)
            });
        }
        let mut save = o.prefs_changed;
        if let Some(s) = self.states.get_mut(&WindowId::RynthAi) {
            // Locked, nothing moves it; a drawer opening on the left moves it left, so the
            // dashboard itself stays where it was.
            if self.rynthai.state.prefs.locked {
                s.grab = None;
            }
            if o.shift.abs() > 0.0 {
                if let Some(pos) = &mut s.pos {
                    pos.0 += o.shift;
                }
            }
            // Bare, it is held by its header: the grab is where in it the pointer took hold.
            if o.drag && !FRAMED {
                if let Some((x, y)) = s.pos {
                    s.grab = Some((ctx.input.mouse.0 - x, ctx.input.mouse.1 - y));
                }
            }
            if o.close {
                s.open = false;
            }
            // Where the dashboard itself was left, its drawers aside, kept with its prefs once
            // it is let go.
            let left = self.rynthai.state.dash_left;
            let at = s.pos.map(|(x, y)| {
                (
                    pyreal_primitives::num::to_i32((x + left).round()),
                    pyreal_primitives::num::to_i32(y.round()),
                )
            });
            if s.grab.is_none() && at.is_some() && at != self.rynthai.state.prefs.at {
                self.rynthai.state.prefs.at = at;
                save = true;
            }
        }
        if self.tip.is_none() {
            self.tip = o.tip;
        }
        if save {
            self.rynthai.save();
        }
        for r in o.requests {
            self.rynthai_request(state, ctx.time, r, out);
        }
    }

    fn rynthai_request(&mut self, state: &GameState, now: f64, r: Request, out: &mut Outcome) {
        match r {
            Request::Run(true) => self.automation.request(AutomationRequest::Resume),
            Request::Run(false) => self.automation.request(AutomationRequest::Pause),
            Request::Switch(Key::Meta, on) => {
                self.automation
                    .request(AutomationRequest::Meta(MetaRequest::Switch(on)));
            }
            Request::Switch(Key::Sort, on) => {
                out.settings
                    .push(("sort-loot".into(), if on { "true" } else { "false" }.into()));
            }
            Request::Switch(key, on) => {
                if let Some(f) = feature(key) {
                    self.automation.view.features.entry(f).or_default().on = on;
                    self.automation
                        .request(AutomationRequest::Switch { feature: f, on });
                }
            }
            Request::Toggle(w) => {
                if let Some((id, tab)) = place(w) {
                    match tab {
                        // Shown on the tab asked for; closed only when it is already on it.
                        Some(t) if self.is_open(id) && self.automation.tab != t => {
                            self.automation.tab = t;
                        }
                        Some(t) => {
                            self.automation.tab = t;
                            self.toggle(id, now);
                        }
                        None => self.toggle(id, now),
                    }
                    if w == Window::LootRules {
                        self.automation.loot_rules_shown = true;
                    }
                }
            }
            Request::Why => {
                let line = if self.automation.view.run_line.trim().is_empty() {
                    "RynthAi: nothing is running.".to_owned()
                } else {
                    format!("RynthAi: {}", self.automation.view.run_line)
                };
                out.requests
                    .push(pyreal_client_contract::UiRequest::DisplayChatText {
                        feedback: pyreal_client_contract::feedback::Feedback::LOCAL,
                        channel: pyreal_client_model::chat::text_type::DEFAULT,
                        text: line,
                    });
            }
            Request::Choose(FileKind::Loot, i) => {
                let name = self
                    .rynthai
                    .view
                    .file(FileKind::Loot)
                    .and_then(|f| f.items.get(i).cloned());
                if let Some(n) = name {
                    self.automation
                        .request(AutomationRequest::Loot(LootAsk::Profile(Some(n))));
                }
            }
            Request::Choose(FileKind::Meta, i) => {
                let name = self
                    .rynthai
                    .view
                    .file(FileKind::Meta)
                    .and_then(|f| f.items.get(i).cloned());
                if let Some(n) = name {
                    self.automation
                        .request(AutomationRequest::Meta(MetaRequest::Choose(n)));
                }
            }
            Request::Choose(FileKind::Nav, i) => {
                self.automation
                    .combat_request(CombatRequest::Hunt(HuntAsk::Route(i)));
            }
            Request::OpenFolder(FileKind::Meta) => {
                self.automation
                    .request(AutomationRequest::Meta(MetaRequest::OpenFolder));
            }
            Request::Reload(FileKind::Meta) => {
                self.automation
                    .request(AutomationRequest::Meta(MetaRequest::Reload));
            }
            Request::Set(Setting::CorpseRange, yards) => {
                let metres = pyreal_primitives::num::to_i32((yards * METRES_PER_YARD).round());
                let metres = u32::try_from(metres.max(1)).unwrap_or(1);
                self.automation
                    .request(AutomationRequest::Loot(LootAsk::Range(metres)));
            }
            Request::ResetRates => self.xp_tracker.rates.reset(now),
            // Nothing behind them here: the panel greys them.
            Request::Choose(..)
            | Request::OpenFolder(_)
            | Request::Reload(_)
            | Request::Set(..) => {
                let _ = state;
            }
        }
    }
}
