//! Where a ported row's value lives and how it is read and set: the dashboard's own settings, Where
//! to Hunt, Auto-Loot's row, the feature switches, Staying Safe, or a window to open. Reading and setting go through what those windows already use, so a change here is the
//! same change as theirs.

use std::collections::HashMap;

use pyreal_plugin_api::BotFeature;
use pyreal_rynthai_panel::{HuntSet, Setting};

use super::ports::{self, Port};
use super::{Data, Val, Windows};
use crate::ui::game::GameState;
use crate::ui::panels::automation::{
    feature_gate, AutomationRequest, CombatRequest, LootAsk,
};
use crate::ui::panels::rynthai::METRES_PER_YARD;
use crate::ui::panels::WindowId;

/// What the window says of a row whose setting has no character to read from.
pub const NO_CHARACTER: &str = "Needs a character in the world.";

/// Where Where to Hunt's values are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HuntField {
    Range,
    Radius,
    Pick,
    OnLogin,
}

/// Where Auto-Loot's row's values are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LootField {
    /// Mine only (0) or my fellowship's too (1).
    Fellows,
    Chests,
    CombineBags,
    /// None (0) for the Keep marks only, or a profile of the folder.
    Profile,
}

/// Where a ported row's value lives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bind {
    /// One of the RynthAi dashboard's own settings: a range or an Auto-Heal line.
    Setting(Setting),
    Hunt(HuntField),
    /// A feature's switch.
    Feature(BotFeature),
    /// Staying Safe's After a death is Stop.
    StopOnDeath,
    Loot(LootField),
    /// A button that opens one of Pyreal's windows.
    Open(WindowId),
}

impl Bind {
    /// Where the value lives, in words, for the audit.
    #[must_use]
    pub fn says(&self) -> String {
        match self {
            Self::Setting(s) => format!("the dashboard's {}", s.key()),
            Self::Hunt(HuntField::Range) => "Where to Hunt: range".to_owned(),
            Self::Hunt(HuntField::Radius) => "Where to Hunt: radius".to_owned(),
            Self::Hunt(HuntField::Pick) => "Where to Hunt: go for".to_owned(),
            Self::Hunt(HuntField::OnLogin) => "Where to Hunt: on login".to_owned(),
            Self::Feature(f) => format!("the {} switch", f.name()),
            Self::StopOnDeath => "Staying Safe: after a death is Stop".to_owned(),
            Self::Loot(LootField::Fellows) => "Auto-Loot: fellows".to_owned(),
            Self::Loot(LootField::Chests) => "Auto-Loot: chests".to_owned(),
            Self::Loot(LootField::CombineBags) => "Auto-Loot: combine bags".to_owned(),
            Self::Loot(LootField::Profile) => "Auto-Loot: profile".to_owned(),
            Self::Open(id) => format!("opens the {} window", id.title()),
        }
    }
}

fn whole(n: f64) -> u32 {
    u32::try_from(pyreal_primitives::num::to_i64_f64(n.round()).max(0)).unwrap_or(0)
}

fn number(v: &Val) -> f64 {
    match v {
        Val::Num(n) => *n,
        Val::Bool(b) => f64::from(u8::from(*b)),
        Val::Pick(i) => f64::from(u32::try_from(*i).unwrap_or(0)),
        Val::Text(_) => 0.0,
    }
}

/// What the window shows rows from, this frame.
pub(super) fn data(w: &Windows, state: &GameState) -> Data {
    let a = &w.automation.view;
    let settings = w.rynthai_settings();
    let mut live: HashMap<&'static str, Val> = HashMap::new();
    let mut held: HashMap<&'static str, String> = HashMap::new();
    let mut items: HashMap<&'static str, Vec<String>> = HashMap::new();
    for port in ports::PORTS {
        let value = match port.bind {
            Bind::Open(_) => continue,
            Bind::Setting(s) => settings
                .iter()
                .find(|(k, _)| *k == s)
                .map(|(_, v)| Val::Num(f64::from(*v))),
            Bind::Hunt(f) if state.in_world => {
                let h = &a.combat.hunt;
                Some(match f {
                    HuntField::Range => Val::Num(f64::from(h.range)),
                    HuntField::Radius => Val::Num(f64::from(h.radius)),
                    HuntField::Pick => Val::Pick(h.pick),
                    HuntField::OnLogin => Val::Bool(h.on_login),
                })
            }
            Bind::Hunt(_) => None,
            Bind::Feature(f) => {
                let g = feature_gate(state, &a.gate_context, f);
                if g.is_refused() {
                    held.insert(
                        port.id,
                        g.sentence()
                            .unwrap_or_else(|| "This world doesn't allow it.".to_owned()),
                    );
                }
                state
                    .in_world
                    .then(|| Val::Bool(a.features.get(&f).is_some_and(|v| v.on)))
            }
            Bind::StopOnDeath => state
                .in_world
                .then(|| Val::Bool(a.combat.safe.choice.after_death == 2)),
            Bind::Loot(f) => a.loot.as_ref().map(|l| match f {
                LootField::Fellows => Val::Pick(usize::from(l.fellows)),
                LootField::Chests => Val::Bool(l.chests),
                LootField::CombineBags => Val::Bool(l.combine_bags),
                LootField::Profile => {
                    let mut names = vec!["(none: Keep marks only)".to_owned()];
                    names.extend(l.profiles.iter().cloned());
                    items.insert(port.id, names);
                    Val::Pick(
                        l.profile
                            .as_ref()
                            .and_then(|p| l.profiles.iter().position(|x| x == p))
                            .map_or(0, |i| i + 1),
                    )
                }
            }),
        };
        match value {
            Some(v) => {
                live.insert(port.id, v);
            }
            None => {
                held.entry(port.id).or_insert_with(|| NO_CHARACTER.to_owned());
            }
        }
    }
    Data {
        live,
        held,
        items,
        pinned: w.rynthai.state.prefs.pinned.clone(),
    }
}

impl Windows {
    /// A row of the window was set: shown at once, and asked of whatever keeps the setting.
    pub(super) fn rynth_write(&mut self, state: &GameState, id: &str, val: Val) {
        let _ = state;
        let Some(port) = ports::port_of(id) else {
            return;
        };
        self.rynth_apply(port, &val);
    }

    /// Sets the setting `port` is bound to; also what the tests call.
    pub fn rynth_apply(&mut self, port: &Port, val: &Val) {
        let n = number(val);
        #[allow(clippy::cast_possible_truncation)]
        // LINT-OK: a setting well within f32.
        let f = n as f32;
        match port.bind {
            Bind::Setting(Setting::CorpseRange) => {
                let metres = pyreal_primitives::num::to_i32((f * METRES_PER_YARD).round());
                let metres = u32::try_from(metres.max(1)).unwrap_or(1);
                self.rynth_loot(LootAsk::Range(metres));
            }
            Bind::Setting(
                s @ (Setting::MonsterRange
                | Setting::NavReach
                | Setting::RingRange
                | Setting::Blast),
            ) => self.rynthai_reach(s, f),
            Bind::Setting(s) => self.rynthai_recharge(s, f),
            Bind::Hunt(HuntField::Range) => self.rynthai_hunt(HuntSet::Range(f)),
            Bind::Hunt(HuntField::Radius) => self.rynthai_hunt(HuntSet::Radius(f)),
            Bind::Hunt(HuntField::Pick) => self.rynthai_hunt(HuntSet::Pick(whole(n) as usize)),
            Bind::Hunt(HuntField::OnLogin) => self.rynthai_hunt(HuntSet::OnLogin(n > 0.5)),
            Bind::Feature(feature) => {
                let on = n > 0.5;
                self.automation.view.features.entry(feature).or_default().on = on;
                self.automation
                    .request(AutomationRequest::Switch { feature, on });
            }
            Bind::StopOnDeath => {
                let mut c = self.automation.view.combat.safe.choice;
                // Stop is the last way; off goes back to the first unless another was in use.
                c.after_death = if n > 0.5 {
                    2
                } else if c.after_death == 2 {
                    0
                } else {
                    c.after_death
                };
                self.automation.view.combat.safe.choice = c;
                self.automation.combat_request(CombatRequest::StaySafe(c));
            }
            Bind::Loot(LootField::Fellows) => self.rynth_loot(LootAsk::Fellows(whole(n) == 1)),
            Bind::Loot(LootField::Chests) => self.rynth_loot(LootAsk::Chests(n > 0.5)),
            Bind::Loot(LootField::CombineBags) => self.rynth_loot(LootAsk::CombineBags(n > 0.5)),
            Bind::Loot(LootField::Profile) => {
                let pick = whole(n) as usize;
                let name = self.automation.view.loot.as_ref().and_then(|l| {
                    pick.checked_sub(1).and_then(|i| l.profiles.get(i).cloned())
                });
                self.rynth_loot(LootAsk::Profile(name));
            }
            Bind::Open(_) => {}
        }
    }

    /// An Auto-Loot setting: shown at once, and asked of the run controller.
    fn rynth_loot(&mut self, ask: LootAsk) {
        if let Some(l) = self.automation.view.loot.as_mut() {
            match &ask {
                LootAsk::Fellows(b) => l.fellows = *b,
                LootAsk::Chests(b) => l.chests = *b,
                LootAsk::CombineBags(b) => l.combine_bags = *b,
                LootAsk::Range(m) => l.range = *m,
                LootAsk::Profile(p) => {
                    l.profile.clone_from(p);
                    l.rules.clear();
                }
                _ => {}
            }
        }
        self.automation.request(AutomationRequest::Loot(ask));
    }
}
