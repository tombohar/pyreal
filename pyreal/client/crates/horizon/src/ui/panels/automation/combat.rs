//! The Auto-Combat tab's own parts: where to hunt, how to fight and staying safe above its rows,
//! and the monster rules editor with its Test button.
//!
//! Horizon only draws: the run controller fills the [`CombatPage`] and takes the player's
//! [`CombatRequest`]s ([`super::Automation::take_combat_requests`]).

use crate::art::Family;
use crate::draw::Rect;
use crate::ui::kit::{self, Ctx};
use crate::ui::paint::{Align, Painter, TextStyle};

use super::super::Windows;

/// What weapon a rule fights with, as the editor shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum WeaponPick {
    /// What the fight's settings say.
    #[default]
    Default,
    /// The best of the player's weapons for the rule's damage.
    Auto,
    Named(String),
}

/// One monster rule as the editor shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleView {
    /// The monster's name; empty for the rule for anything else.
    pub name: String,
    /// It covers every monster whose name holds `name`; off, the one monster of that name.
    pub part: bool,
    /// Higher is fought first; -1 leaves it alone.
    pub priority: i32,
    pub attack: bool,
    /// The damage type's key ("fire"); `None` picks it.
    pub damage: Option<String>,
    pub weapon: WeaponPick,
    /// The debuffs' keys, in the order they are cast.
    pub debuffs: Vec<String>,
    /// How it is fought, by key ("melee", "war"); empty as its weapon fights.
    pub style: String,
    /// The attack height's key; `None` as the fight says.
    pub height: Option<String>,
    /// A power mode's key ("reckless") or a percent; empty as the fight says.
    pub power: String,
    /// The second vulnerability's damage type key; `None` casts none.
    pub second_vulnerability: Option<String>,
    /// The off hand's key; `None` as the fight says.
    pub off_hand: Option<String>,
    /// The spell shapes it may be fought with, by key; empty for any.
    pub shapes: Vec<String>,
    /// The item it holds in the off hand, by name, over `off_hand`; `None` names none.
    pub off_hand_item: Option<String>,
    /// A match expression (VTank's, as RynthAi reads it) the monster must also meet; empty
    /// matches by name alone.
    pub expression: String,
    /// Pull it away before fighting it; `None` as the rule for anything else says.
    pub kite: Option<bool>,
    /// The element of the pet summoned against it, by key; `None` as the fight says.
    pub pet_damage: Option<String>,
    /// Debuffs the player typed in, by spell name or base name.
    pub custom_debuffs: Vec<String>,
    /// What the rule says to do, in a sentence.
    pub sentence: String,
}

impl Default for RuleView {
    fn default() -> Self {
        Self {
            name: String::new(),
            part: false,
            priority: 1,
            attack: true,
            damage: None,
            weapon: WeaponPick::Default,
            debuffs: Vec::new(),
            style: String::new(),
            height: None,
            power: String::new(),
            second_vulnerability: None,
            off_hand: None,
            shapes: Vec::new(),
            off_hand_item: None,
            expression: String::new(),
            kite: None,
            pet_damage: None,
            custom_debuffs: Vec::new(),
            sentence: String::new(),
        }
    }
}

impl RuleView {
    /// Its name for the player.
    #[must_use]
    pub fn title(&self) -> &str {
        if self.name.trim().is_empty() {
            "Anything else"
        } else {
            &self.name
        }
    }
}

/// What the run controller says for the Auto-Combat tab.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CombatPage {
    pub rules: Vec<RuleView>,
    /// The weapons and casters carried, by name, for a rule's weapon.
    pub weapons: Vec<String>,
    /// The monster the player has selected: its id and name.
    pub selected: Option<(u32, String)>,
    /// What the last Test said.
    pub tested: Vec<String>,
    /// How it attacks, in a line.
    pub attack: String,
    /// Under this percent of health Drain Health counts the health it gives back; 0 never.
    pub drain_under: u32,
    /// What happens after a death and when a run stops.
    pub safe: SafeView,
    /// Where to hunt: the route, the area and the rooms.
    pub hunt: HuntView,
    /// The ranges the RynthAi window sets, while a character is in the world.
    pub reach: Option<ReachView>,
}

/// The ranges as the engine holds them, in whole metres but the nav reach.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReachView {
    /// How far off a monster is fought.
    pub monster: u32,
    /// How near monsters stand for a ring; 0 casts none.
    pub ring: u32,
    /// How far out a blast counts monsters; 0 sets no limit of its own.
    pub blast: u32,
    /// How near a nav point counts as reached, in tenths of a metre.
    pub nav_tenths: u32,
}

/// A range the player changed, in [`ReachView`]'s units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReachAsk {
    Monster(u32),
    Ring(u32),
    Blast(u32),
    /// Tenths of a metre.
    Nav(u32),
}

/// The Where to Hunt section as the run controller fills it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HuntView {
    /// The route files, by name.
    pub routes: Vec<String>,
    /// The chosen route, by its place in `routes`.
    pub route: Option<usize>,
    /// What the route is, or why it can't be followed.
    pub route_line: String,
    /// Points taken so far, while a route is being recorded.
    pub recording: Option<usize>,
    /// The area's radius, metres; 0 for anywhere.
    pub radius: u32,
    /// How far a hunt outdoors goes for its next monster, metres (RynthAi's Hunt Range).
    pub range: u32,
    /// With no monster in range it roams the area; off, it waits where it is.
    pub roam: bool,
    /// Which monster it goes for: nearest, biggest pack or most XP, by place.
    pub pick: usize,
    /// Hunting an area, with Auto-Combat, goes on at login (RynthAi's Hunt On Login).
    pub on_login: bool,
    /// Where the area's middle is, in words.
    pub centre: String,
    /// How long a dungeon's room waits to be visited again, minutes.
    pub revisit: u32,
    /// How far the hunt has got, in a sentence; empty while it is not hunting.
    pub progress: String,
    pub testing: bool,
    /// While a meta is on, what it chose: "The meta chooses where to hunt. Now: the route Colier
    /// Loop, from its state Hunt." The route pick is greyed.
    pub meta_says: Option<String>,
}

impl Default for HuntView {
    fn default() -> Self {
        Self {
            routes: Vec::new(),
            route: None,
            route_line: NO_ROUTES.into(),
            recording: None,
            radius: 60,
            range: 175,
            roam: true,
            pick: 0,
            on_login: false,
            centre: "where you stand when it starts".into(),
            revisit: 10,
            progress: String::new(),
            testing: false,
            meta_says: None,
        }
    }
}

/// What the route line says with no route files.
pub const NO_ROUTES: &str = "There are no routes yet. Record one, or import a route file.";

/// The radii the area's stepper offers, metres, as RynthAi's Hunt Radius goes: 0 is anywhere.
/// Any other, to [`RADIUS_MOST`], is typed in the box beside it.
pub const RADII: [u32; 12] = [0, 30, 45, 60, 80, 100, 150, 200, 300, 500, 1000, 2000];
/// The most the area's radius can be, metres (RynthAi's Hunt Radius).
pub const RADIUS_MOST: u32 = 2000;
/// The area radius box's keyboard id.
pub const RADIUS_FIELD: u32 = 0x0C4A_7710;
/// The waits before a room is visited again, minutes.
pub const REVISITS: [u32; 6] = [2, 5, 10, 15, 20, 30];

/// A radius as the stepper names it.
#[must_use]
pub fn radius_words(r: u32) -> String {
    if r == 0 {
        "Anywhere".to_owned()
    } else {
        format!("Within {r} metres")
    }
}

/// A revisit wait as the stepper names it.
#[must_use]
pub fn revisit_words(m: u32) -> String {
    match m {
        1 => "Rooms again after a minute".to_owned(),
        m => format!("Rooms again after {m} minutes"),
    }
}

/// What the player asked of Where to Hunt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HuntAsk {
    /// Follow the route at this place in the list.
    Route(usize),
    /// Start or stop recording a route.
    Record(bool),
    Radius(u32),
    /// The area's middle where the character stands.
    CentreHere,
    Revisit(u32),
    /// Start or stop Test Mode.
    TestMode(bool),
    /// How far a hunt outdoors goes for its next monster, metres.
    Range(u32),
    /// Roam the area with no monster in range, or wait.
    Roam(bool),
    /// Which monster it goes for, by place: nearest, biggest pack, most XP.
    Pick(usize),
    /// Hunting an area, with Auto-Combat, on at login or not.
    OnLogin(bool),
}

/// The Staying Safe section's choices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SafeChoice {
    /// What happens after a death, by its place in [`AFTER_DEATH`].
    pub after_death: usize,
    /// This many deaths in an hour stop the run.
    pub deaths: u32,
    /// The player's own limit in hours; 0 for none.
    pub hours: u32,
    /// Log out this many minutes after a stop; 0 stays.
    pub log_out_minutes: u32,
}

impl Default for SafeChoice {
    fn default() -> Self {
        Self {
            after_death: 0,
            deaths: 3,
            hours: 8,
            log_out_minutes: 0,
        }
    }
}

/// The Staying Safe section as the run controller fills it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SafeView {
    pub choice: SafeChoice,
    /// When it stops, in a sentence.
    pub stop: String,
    /// What it does after a stop, in a sentence.
    pub then: String,
}

/// What happens after a death, as the section steps through it.
pub const AFTER_DEATH: [&str; 3] = [
    "Rebuff, go back and take the corpse back",
    "Rebuff and go back, leaving the corpse",
    "Stop",
];

/// The deaths in an hour the section offers.
pub const DEATHS: [u32; 6] = [1, 2, 3, 4, 5, 10];
/// The limits in hours it offers; 0 for none.
pub const HOURS: [u32; 9] = [0, 1, 2, 4, 6, 8, 10, 12, 24];
/// The logouts after a stop it offers, in minutes; 0 stays.
pub const LOG_OUT: [u32; 5] = [0, 1, 5, 15, 30];

/// A count of deaths in an hour as the stepper names it.
#[must_use]
pub fn deaths_words(n: u32) -> String {
    if n == 1 {
        "1 death in an hour".to_owned()
    } else {
        format!("{n} deaths in an hour")
    }
}

/// A limit in hours as the stepper names it.
#[must_use]
pub fn hours_words(h: u32) -> String {
    match h {
        0 => "No time limit".to_owned(),
        1 => "1 hour".to_owned(),
        h => format!("{h} hours"),
    }
}

/// A logout after a stop as the stepper names it.
#[must_use]
pub fn log_out_words(m: u32) -> String {
    match m {
        0 => "Stay where it stops".to_owned(),
        1 => "Log out a minute later".to_owned(),
        m => format!("Log out {m} minutes later"),
    }
}

/// The Drain Health lines the row offers, percent of health; 0 counts its damage alone.
pub const DRAIN_UNDER: [u32; 7] = [0, 50, 60, 70, 80, 90, 100];

/// A Drain Health line as the stepper names it.
#[must_use]
pub fn drain_words(percent: u32) -> String {
    match percent {
        0 => "For its damage alone".to_owned(),
        100 => "Whenever you are hurt".to_owned(),
        n => format!("Under {n} percent health"),
    }
}

/// The place of `v` in `list`, or of the nearest above it.
fn place_of(list: &[u32], v: u32) -> usize {
    list.iter().position(|x| *x >= v).unwrap_or(list.len() - 1)
}

/// What the player asked of Auto-Combat's rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CombatRequest {
    /// Change rule `at`, or add one before the rule for anything else.
    SetRule {
        at: Option<usize>,
        rule: Box<RuleView>,
    },
    RemoveRule(usize),
    /// Say what the rules would do with the monster of this id.
    Test(u32),
    /// The Staying Safe section changed.
    StaySafe(SafeChoice),
    /// Show the While You Were Away report of the last run.
    ShowReport,
    /// Where to Hunt changed.
    Hunt(HuntAsk),
    /// The Drain Health line changed, in percent of health.
    DrainUnder(u32),
    /// One of the RynthAi window's ranges changed.
    Reach(ReachAsk),
    /// A summoning or pull-away setting changed, from the Monsters window.
    Pets(PetsAsk),
    /// A change to the route open in the Navigation window.
    Nav(crate::ui::panels::navigation::NavRequest),
}

/// A summoning or pull-away setting the player changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PetsAsk {
    Summon(bool),
    /// How near the monsters stand for a pet, metres.
    Range(u32),
    /// How many monsters must be near.
    Monsters(u32),
    /// Refill an empty essence with an Encapsulated Spirit.
    Refill(bool),
    /// The element preferred where a rule names none, by key; `None` by the monster's weakness.
    Element(Option<String>),
    /// How far a pull-away drags a monster, metres.
    KiteMetres(u32),
    /// Land a hit before fleeing.
    KiteTagFirst(bool),
}

/// The damage types a rule can name, by key and name; the first picks.
pub const DAMAGES: [(&str, &str); 9] = [
    ("", "Picked for it"),
    ("fire", "Fire"),
    ("cold", "Cold"),
    ("acid", "Acid"),
    ("lightning", "Lightning"),
    ("slash", "Slashing"),
    ("pierce", "Piercing"),
    ("bludgeon", "Bludgeoning"),
    ("nether", "Nether"),
];

/// The debuffs the editor offers, by key and name.
pub const DEBUFFS: [(&str, &str); 6] = [
    ("vulnerability", "Vulnerability"),
    ("imperil", "Imperil"),
    ("yield", "Magic Yield"),
    ("fester", "Fester"),
    ("broadside", "Broadside of a Barn"),
    ("corruption", "Corruption"),
];

/// How a rule fights, by key and name.
pub const STYLES: [(&str, &str); 6] = [
    ("", "As its weapon does"),
    ("melee", "Melee"),
    ("missile", "Missile"),
    ("war", "War Magic"),
    ("void", "Void Magic"),
    ("drain", "Drain and Harm"),
];

/// A rule's attack height, by key and name.
const HEIGHTS: [(&str, &str); 4] = [
    ("", "As the fight says"),
    ("high", "High"),
    ("medium", "Medium"),
    ("low", "Low"),
];

/// A rule's attack power, by key and name.
const POWERS: [(&str, &str); 10] = [
    ("", "As the fight says"),
    ("high", "Full"),
    ("reckless", "Reckless"),
    ("variable", "Varied"),
    ("reckless-variable", "Reckless, varied"),
    ("20", "20 percent"),
    ("40", "40 percent"),
    ("60", "60 percent"),
    ("80", "80 percent"),
    ("100", "100 percent"),
];

/// A rule's off hand, by key and name.
const OFF_HANDS: [(&str, &str); 5] = [
    ("", "As the fight says"),
    ("auto", "Put back what was there"),
    ("shield", "A shield"),
    ("weapon", "A second weapon"),
    ("none", "Left alone"),
];

/// The spell shapes a rule may be kept to, by key and name.
pub const SHAPES: [(&str, &str); 6] = [
    ("bolt", "Bolt"),
    ("streak", "Streak"),
    ("arc", "Arc"),
    ("ring", "Ring"),
    ("blast", "Blast"),
    ("wall", "Wall"),
];

/// The priorities the editor steps through.
const PRIORITIES: [&str; 6] = ["Leave it alone", "0", "1", "2", "3", "4"];

impl Windows {
    /// Where to hunt, how to fight and when to stop, from `y` down; how tall it was.
    pub(in crate::ui::panels) fn combat_sections(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        x: f32,
        y: f32,
        width: f32,
    ) -> f32 {
        let k = p.scale;
        let head = TextStyle::new(Family::Body, 14.0, ctx.colours.text()).edge(ctx.colours.edge());
        let small = TextStyle::new(Family::Body, 12.0, ctx.colours.dim()).edge(ctx.colours.edge());
        let page = self.automation.view.combat.clone();
        let rules_line = rules_summary(&page.rules);
        let mut at = y;
        at += self.where_to_hunt(p, ctx, x, at, width, &page.hunt);
        let sections: [(&str, Vec<String>); 1] =
            [("How to Fight", vec![rules_line, page.attack.clone()])];
        for (title, lines) in sections {
            p.text(&head, x, at, title);
            self.said(title);
            if title == "How to Fight" {
                let label = "Edit Monster Rules";
                let r = Rect::new(
                    x + width - kit::button_label_width(p, label) - 24.0 * k,
                    at - 2.0 * k,
                    kit::button_label_width(p, label) + 24.0 * k,
                    22.0 * k,
                );
                self.automation.controls.push((label.into(), r));
                self.said(label);
                if kit::button(p, ctx, r, label, true) {
                    self.automation.editing = true;
                    self.automation.rule_at = 0;
                }
                if ctx.input.hover(&r) {
                    self.automation_tip(
                        label,
                        vec![
                            "Opens the monster rules: what to do with each monster by its name."
                                .into(),
                        ],
                    );
                }
            }
            at += 20.0 * k;
            for l in lines.iter().filter(|l| !l.trim().is_empty()) {
                for w in p.wrap(&small, l, width - 12.0 * k) {
                    p.text(&small, x + 12.0 * k, at, &w);
                    at += 16.0 * k;
                }
                self.said(l);
            }
            if title == "How to Fight" {
                at += self.drain_row(p, ctx, x, at, page.drain_under);
            }
            at += 6.0 * k;
        }
        at += self.staying_safe(p, ctx, x, at, width, &page.safe);
        at - y
    }

    /// The Drain Health row at `y`: the health line under which a drain counts its healing; how
    /// tall it was.
    fn drain_row(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        x: f32,
        y: f32,
        now: u32,
    ) -> f32 {
        let k = p.scale;
        let small = TextStyle::new(Family::Body, 12.0, ctx.colours.dim()).edge(ctx.colours.edge());
        let label = "Drain Health";
        p.text(&small, x + 12.0 * k, y + 4.0 * k, label);
        self.said(label);
        let words: Vec<String> = DRAIN_UNDER.iter().map(|d| drain_words(*d)).collect();
        let words_ref: Vec<&str> = words.iter().map(String::as_str).collect();
        let w = words_ref
            .iter()
            .map(|n| kit::button_label_width(p, n))
            .fold(0.0_f32, f32::max)
            + 64.0 * k;
        let r = Rect::new(x + 110.0 * k, y, w, 22.0 * k);
        self.automation.controls.push((label.into(), r));
        let i = place_of(&DRAIN_UNDER, now);
        self.said(words_ref[i]);
        if let Some(n) = kit::stepper(p, ctx, r, &words_ref, i) {
            self.automation.view.combat.drain_under = DRAIN_UNDER[n];
            self.automation
                .combat_requests
                .push(CombatRequest::DrainUnder(DRAIN_UNDER[n]));
        }
        if ctx.input.hover(&r) {
            self.automation_tip(
                label,
                vec!["Health under this share makes Drain Health worth more in a fight, so it heals you while it hurts the monster.".into()],
            );
        }
        28.0 * k
    }

    /// The Where to Hunt section from `y` down: Test Mode by its title, the route and Record, the
    /// area's radius and Centre Here, the rooms' wait, and how far the hunt has got; how tall it
    /// was.
    #[allow(clippy::too_many_lines)]
    fn where_to_hunt(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        x: f32,
        y: f32,
        width: f32,
        hunt: &HuntView,
    ) -> f32 {
        let k = p.scale;
        let head = TextStyle::new(Family::Body, 14.0, ctx.colours.text()).edge(ctx.colours.edge());
        let small = TextStyle::new(Family::Body, 12.0, ctx.colours.dim()).edge(ctx.colours.edge());
        let title = "Where to Hunt";
        p.text(&head, x, y, title);
        self.said(title);
        let mut asks: Vec<HuntAsk> = Vec::new();
        let fits = |p: &mut Painter<'_>, names: &[&str]| {
            names
                .iter()
                .map(|n| kit::button_label_width(p, n))
                .fold(0.0_f32, f32::max)
                + 64.0 * k
        };
        let button = |p: &mut Painter<'_>, label: &str, right: f32, at: f32| {
            let w = kit::button_label_width(p, label) + 24.0 * k;
            Rect::new(right - w, at, w, 22.0 * k)
        };
        // Test Mode, by the title.
        let label = if hunt.testing {
            "Stop Test Mode"
        } else {
            "Start Test Mode"
        };
        let r = button(p, label, x + width, y - 2.0 * k);
        self.automation.controls.push(("Test Mode".into(), r));
        self.said(label);
        if kit::button(p, ctx, r, label, true) {
            asks.push(HuntAsk::TestMode(!hunt.testing));
        }
        if ctx.input.hover(&r) {
            self.automation_tip(
                "Test Mode",
                vec!["Walks the route or the area without fighting, and says in the log what it would fight.".into()],
            );
        }
        let mut at = y + 22.0 * k;
        let label_w = 86.0 * k;
        if let Some(m) = &hunt.meta_says {
            let rest = small.colour(super::REST);
            for w in p.wrap(&rest, m, width - 12.0 * k) {
                p.text(&rest, x + 12.0 * k, at, &w);
                at += 16.0 * k;
            }
            self.said(m);
            at += 4.0 * k;
        }
        // The route.
        p.text(&small, x + 12.0 * k, at + 4.0 * k, "Route");
        self.said("Route");
        let record = if hunt.recording.is_some() {
            "Stop Recording"
        } else {
            "Record"
        };
        let rr = button(p, record, x + width, at);
        if hunt.meta_says.is_some() {
            p.text(&small, x + label_w, at + 4.0 * k, "Set by the meta");
            self.said("Set by the meta");
        } else if hunt.routes.is_empty() {
            p.text(&small, x + label_w, at + 4.0 * k, "None yet");
            self.said("None yet");
        } else {
            let names: Vec<&str> = hunt
                .routes
                .iter()
                .map(|n| n.trim_end_matches(".nav"))
                .collect();
            let w = fits(p, &names).min(rr.x - 8.0 * k - (x + label_w));
            let r = Rect::new(x + label_w, at, w, 22.0 * k);
            self.automation.controls.push(("Route".into(), r));
            let i = hunt.route.unwrap_or(0).min(names.len() - 1);
            if hunt.route.is_some() {
                self.said(names[i]);
            }
            if let Some(n) = kit::stepper(p, ctx, r, &names, i) {
                asks.push(HuntAsk::Route(n));
            }
            if ctx.input.hover(&r) {
                self.automation_tip(
                    "Route",
                    vec!["The route Hunting a route follows, from the routes in your RynthSuite Nav folder.".into()],
                );
            }
        }
        self.automation.controls.push(("Record".into(), rr));
        self.said(record);
        if kit::button(p, ctx, rr, record, true) {
            asks.push(HuntAsk::Record(hunt.recording.is_none()));
        }
        if ctx.input.hover(&rr) {
            self.automation_tip(
                "Record",
                vec![
                    "Records a route as you walk it. Stop Recording keeps it with your routes."
                        .into(),
                ],
            );
        }
        at += 26.0 * k;
        let line = match hunt.recording {
            Some(n) => format!("Recording: {n} points so far."),
            // The meta's line above says which route it walks.
            None if hunt.meta_says.is_some() => String::new(),
            None => hunt.route_line.clone(),
        };
        for w in p.wrap(&small, &line, width - 12.0 * k) {
            p.text(&small, x + 12.0 * k, at, &w);
            at += 16.0 * k;
        }
        self.said(&line);
        at += 4.0 * k;
        // The area: its radius and middle, and a dungeon's rooms.
        p.text(&small, x + 12.0 * k, at + 4.0 * k, "Area");
        self.said("Area");
        let mut radii: Vec<String> = RADII.iter().map(|r| radius_words(*r)).collect();
        let rw = fits(p, &radii.iter().map(String::as_str).collect::<Vec<_>>());
        let r = Rect::new(x + label_w, at, rw, 22.0 * k);
        self.automation.controls.push(("Radius".into(), r));
        let ri = place_of(&RADII, hunt.radius);
        // A radius typed between two of the stepper's says itself.
        if RADII[ri] != hunt.radius {
            radii[ri] = radius_words(hunt.radius);
        }
        let radii_ref: Vec<&str> = radii.iter().map(String::as_str).collect();
        self.said(radii_ref[ri]);
        if let Some(n) = kit::stepper(p, ctx, r, &radii_ref, ri) {
            asks.push(HuntAsk::Radius(RADII[n]));
        }
        if ctx.input.hover(&r) {
            self.automation_tip(
                "Radius",
                vec![
                    "How far from its middle Hunting an area roams and picks monsters to walk to \
                     outdoors (Auto-Combat fights what comes within its own range). Anywhere: no \
                     limit."
                        .into(),
                ],
            );
        }
        // Any radius typed: the metres, Enter.
        let br = Rect::new(r.right() + 6.0 * k, at, 64.0 * k, 22.0 * k);
        self.automation.controls.push(("Radius metres".into(), br));
        let was = self.typing_field == RADIUS_FIELD;
        let mut text = match (&self.automation.radius_typed, was) {
            (Some(t), true) => t.clone(),
            _ => hunt.radius.to_string(),
        };
        let entered = kit::text_box_aligned(
            p,
            ctx,
            br,
            &mut text,
            &mut self.typing_field,
            RADIUS_FIELD,
            Align::Right,
        );
        let typing = self.typing_field == RADIUS_FIELD;
        // Taken up afresh: the number is typed in place of the one shown.
        if typing && !was {
            text.clear();
        }
        if entered {
            if let Ok(m) = text.trim().parse::<u32>() {
                asks.push(HuntAsk::Radius(m.min(RADIUS_MOST)));
            }
            self.typing_field = 0;
        }
        self.automation.radius_typed = (typing && !entered).then_some(text);
        if ctx.input.hover(&br) {
            self.automation_tip(
                "Radius",
                vec![format!(
                    "Type any radius, 0 (anywhere) to {RADIUS_MOST} metres, then press Enter."
                )],
            );
        }
        let here = "Centre Here";
        let cr = Rect::new(
            br.right() + 8.0 * k,
            at,
            kit::button_label_width(p, here) + 24.0 * k,
            22.0 * k,
        );
        self.automation.controls.push((here.into(), cr));
        self.said(here);
        if kit::button(p, ctx, cr, here, true) {
            asks.push(HuntAsk::CentreHere);
        }
        if ctx.input.hover(&cr) {
            self.automation_tip(
                here,
                vec!["Makes where you stand the middle of the area.".into()],
            );
        }
        at += 26.0 * k;
        let centre = format!("Centred on {}.", hunt.centre);
        for w in p.wrap(&small, &centre, width - 12.0 * k) {
            p.text(&small, x + 12.0 * k, at, &w);
            at += 16.0 * k;
        }
        self.said(&centre);
        at += 4.0 * k;
        // A dungeon's rooms: how long each waits to be visited again.
        p.text(&small, x + 12.0 * k, at + 4.0 * k, "Dungeon");
        self.said("Dungeon");
        let waits: Vec<String> = REVISITS.iter().map(|m| revisit_words(*m)).collect();
        let waits_ref: Vec<&str> = waits.iter().map(String::as_str).collect();
        let r = Rect::new(x + label_w, at, fits(p, &waits_ref), 22.0 * k);
        self.automation.controls.push(("Rooms".into(), r));
        let wi = place_of(&REVISITS, hunt.revisit);
        self.said(waits_ref[wi]);
        if let Some(n) = kit::stepper(p, ctx, r, &waits_ref, wi) {
            asks.push(HuntAsk::Revisit(REVISITS[n]));
        }
        if ctx.input.hover(&r) {
            self.automation_tip(
                "Rooms",
                vec!["In a dungeon, Hunting an area patrols its rooms and visits each again after this long.".into()],
            );
        }
        at += 26.0 * k;
        let lines: Vec<String> = [hunt.progress.clone()]
            .into_iter()
            .filter(|l| !l.trim().is_empty())
            .collect();
        for l in &lines {
            for w in p.wrap(&small, l, width - 12.0 * k) {
                p.text(&small, x + 12.0 * k, at, &w);
                at += 16.0 * k;
            }
            self.said(l);
        }
        for a in asks {
            self.automation.combat_requests.push(CombatRequest::Hunt(a));
        }
        at + 6.0 * k - y
    }

    /// The Staying Safe section from `y` down: what happens after a death, when a run stops and
    /// what it does then, each a stepper; how tall it was.
    fn staying_safe(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        x: f32,
        y: f32,
        width: f32,
        safe: &SafeView,
    ) -> f32 {
        let k = p.scale;
        let head = TextStyle::new(Family::Body, 14.0, ctx.colours.text()).edge(ctx.colours.edge());
        let small = TextStyle::new(Family::Body, 12.0, ctx.colours.dim()).edge(ctx.colours.edge());
        let title = "Staying Safe";
        p.text(&head, x, y, title);
        self.said(title);
        let mut at = y + 22.0 * k;
        let label_w = 110.0 * k;
        let fits = |p: &mut Painter<'_>, names: &[&str]| {
            names
                .iter()
                .map(|n| kit::button_label_width(p, n))
                .fold(0.0_f32, f32::max)
                + 64.0 * k
        };
        let c = safe.choice;
        let mut next = c;
        let field = |at: f32, from: f32, w: f32| Rect::new(from, at, w, 22.0 * k);
        // When I die.
        p.text(&small, x + 12.0 * k, at + 4.0 * k, "When I die");
        self.said("When I die");
        let w = fits(p, &AFTER_DEATH).min(width - label_w);
        let r = field(at, x + label_w, w);
        self.automation.controls.push(("When I die".into(), r));
        let at_death = c.after_death.min(AFTER_DEATH.len() - 1);
        self.said(AFTER_DEATH[at_death]);
        if let Some(n) = kit::stepper(p, ctx, r, &AFTER_DEATH, at_death) {
            next.after_death = n;
        }
        if ctx.input.hover(&r) {
            self.automation_tip(
                "When I die",
                vec!["What Keep Hunting While I Am Away does after a death. Going back waits for the buffs to come back first.".into()],
            );
        }
        at += 28.0 * k;
        // Stop after: deaths in an hour, and the player's own limit.
        p.text(&small, x + 12.0 * k, at + 4.0 * k, "Stop after");
        self.said("Stop after");
        let deaths: Vec<String> = DEATHS.iter().map(|n| deaths_words(*n)).collect();
        let deaths_ref: Vec<&str> = deaths.iter().map(String::as_str).collect();
        let deaths_w = fits(p, &deaths_ref);
        let r = field(at, x + label_w, deaths_w);
        self.automation.controls.push(("Deaths".into(), r));
        let di = place_of(&DEATHS, c.deaths);
        self.said(deaths_ref[di]);
        if let Some(n) = kit::stepper(p, ctx, r, &deaths_ref, di) {
            next.deaths = DEATHS[n];
        }
        if ctx.input.hover(&r) {
            self.automation_tip(
                "Deaths",
                vec!["This many deaths within an hour stop the run.".into()],
            );
        }
        let hours: Vec<String> = HOURS.iter().map(|h| hours_words(*h)).collect();
        let hours_ref: Vec<&str> = hours.iter().map(String::as_str).collect();
        let r = field(at, x + label_w + deaths_w + 8.0 * k, fits(p, &hours_ref));
        self.automation.controls.push(("Hours".into(), r));
        let hi = place_of(&HOURS, c.hours);
        self.said(hours_ref[hi]);
        if let Some(n) = kit::stepper(p, ctx, r, &hours_ref, hi) {
            next.hours = HOURS[n];
        }
        if ctx.input.hover(&r) {
            self.automation_tip(
                "Hours",
                vec!["The longest a run goes on. The server's own limit stops it sooner where it has one.".into()],
            );
        }
        at += 28.0 * k;
        // Then.
        p.text(&small, x + 12.0 * k, at + 4.0 * k, "Then");
        self.said("Then");
        let outs: Vec<String> = LOG_OUT.iter().map(|m| log_out_words(*m)).collect();
        let outs_ref: Vec<&str> = outs.iter().map(String::as_str).collect();
        let r = field(at, x + label_w, fits(p, &outs_ref));
        self.automation.controls.push(("Then".into(), r));
        let oi = place_of(&LOG_OUT, c.log_out_minutes);
        self.said(outs_ref[oi]);
        if let Some(n) = kit::stepper(p, ctx, r, &outs_ref, oi) {
            next.log_out_minutes = LOG_OUT[n];
        }
        if ctx.input.hover(&r) {
            self.automation_tip(
                "Then",
                vec!["After a stop you didn't ask for, the character stops casting and goes to peace. It can log out a while later so it doesn't stand in a dungeon all day. Any key you press first keeps it in the world.".into()],
            );
        }
        at += 26.0 * k;
        // The Then stepper says what it does after a stop; the line says when it stops.
        if !safe.stop.trim().is_empty() {
            for w in p.wrap(&small, &safe.stop, width - 12.0 * k) {
                p.text(&small, x + 12.0 * k, at, &w);
                at += 16.0 * k;
            }
            self.said(&safe.stop);
        }
        if next != c {
            self.automation.view.combat.safe.choice = next;
            self.automation
                .combat_requests
                .push(CombatRequest::StaySafe(next));
        }
        at + 6.0 * k - y
    }

    /// The monster rules editor over `page`: the rules on the left, the chosen rule's fields on
    /// the right, and the Test button's answer under them.
    #[allow(clippy::too_many_lines)]
    pub(in crate::ui::panels) fn combat_editor(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        page: Rect,
    ) {
        let k = p.scale;
        let text = TextStyle::new(Family::Body, 14.0, ctx.colours.text()).edge(ctx.colours.edge());
        let small = TextStyle::new(Family::Body, 12.0, ctx.colours.dim()).edge(ctx.colours.edge());
        let view = self.automation.view.combat.clone();
        let left = page.x + 8.0 * k;
        let intro = "The first rule for a monster's name decides what to do with it, and Anything else decides the rest.";
        let mut y = page.y;
        for l in p.wrap(&small, intro, page.w - 16.0 * k) {
            p.text(&small, left, y, &l);
            y += 16.0 * k;
        }
        self.said(intro);
        y += 6.0 * k;
        let list_w = (page.w * 0.38).round();
        let list = Rect::new(left, y, list_w, page.bottom() - y - 34.0 * k);
        kit::well(p, list);
        let row_h = 26.0 * k;
        if self.automation.rule_at >= view.rules.len() {
            self.automation.rule_at = view.rules.len().saturating_sub(1);
        }
        p.list.push_clip(list);
        for (i, r) in view.rules.iter().enumerate() {
            #[allow(clippy::cast_precision_loss)]
            let rr = Rect::new(
                list.x + 4.0 * k,
                list.y + 4.0 * k + row_h * i as f32,
                list.w - 8.0 * k,
                row_h,
            );
            if rr.bottom() > list.bottom() {
                break;
            }
            let chosen = i == self.automation.rule_at;
            if chosen {
                p.fill(rr, 0x4080_6040);
            }
            let style = if r.priority < 0 { small } else { text };
            let title = r.title().to_owned();
            p.text(
                &style,
                rr.x + 6.0 * k,
                rr.y + 5.0 * k,
                &p.fit(&style, &title, rr.w - 70.0 * k),
            );
            let pr = if r.priority < 0 {
                "Left alone".to_owned()
            } else {
                format!("Priority {}", r.priority)
            };
            let pw = p.measure(&small, &pr);
            p.text(&small, rr.right() - pw - 6.0 * k, rr.y + 6.0 * k, &pr);
            self.said(&title);
            self.said(&pr);
            self.automation.controls.push((format!("rule {title}"), rr));
            if ctx.over(&rr) && ctx.input.clicked(&rr) {
                self.automation.rule_at = i;
            }
        }
        p.list.pop_clip();
        // Under the list: a rule from the selected monster, and removing the chosen one.
        let by = list.bottom() + 6.0 * k;
        let add = "Add the Selected Monster";
        let add_r = Rect::new(
            left,
            by,
            kit::button_label_width(p, add) + 24.0 * k,
            24.0 * k,
        );
        let can_add = view
            .selected
            .as_ref()
            .is_some_and(|(_, name)| !view.rules.iter().any(|r| r.name.eq_ignore_ascii_case(name)));
        self.automation.controls.push((add.into(), add_r));
        self.said(add);
        if kit::button(p, ctx, add_r, add, can_add) {
            if let Some((_, name)) = &view.selected {
                let rule = RuleView {
                    name: name.clone(),
                    ..RuleView::default()
                };
                self.automation.add_rule(rule);
            }
        }
        if ctx.input.hover(&add_r) {
            let tip = match &view.selected {
                Some((_, n)) if can_add => format!("Adds a rule for {n}."),
                Some((_, n)) => format!("{n} has a rule already."),
                None => "Select a monster first.".to_owned(),
            };
            self.automation_tip(add, vec![tip]);
        }
        let remove = "Remove";
        let rm_r = Rect::new(
            add_r.right() + 8.0 * k,
            by,
            kit::button_label_width(p, remove) + 24.0 * k,
            24.0 * k,
        );
        let chosen = view.rules.get(self.automation.rule_at).cloned();
        let can_remove = chosen.as_ref().is_some_and(|r| !r.name.trim().is_empty());
        self.automation.controls.push((remove.into(), rm_r));
        self.said(remove);
        if kit::button(p, ctx, rm_r, remove, can_remove) {
            let at = self.automation.rule_at;
            self.automation
                .combat_requests
                .push(CombatRequest::RemoveRule(at));
            self.automation.view.combat.rules.remove(at);
            self.automation.rule_at = at.saturating_sub(1);
        }
        if ctx.input.hover(&rm_r) {
            self.automation_tip(
                remove,
                vec![if can_remove {
                    "Removes the chosen rule.".into()
                } else {
                    "The rule for anything else stays.".into()
                }],
            );
        }
        // The chosen rule's fields.
        let Some(rule) = chosen else {
            return;
        };
        let fx = list.right() + 16.0 * k;
        let fw = page.right() - fx - 8.0 * k;
        let mut fy = list.y;
        let title = rule.title().to_owned();
        // The rule's fields are on two pages: what is done, and how it is fought.
        let page_name = if self.automation.rule_more {
            "Back"
        } else {
            "How It Fights"
        };
        let more_w = kit::button_label_width(p, page_name) + 24.0 * k;
        let more_r = Rect::new(fx + fw - more_w, fy - 4.0 * k, more_w, 22.0 * k);
        let shown = p.fit(&text, &title, fw - more_w - 8.0 * k);
        p.text(&text, fx, fy, &shown);
        self.said(&title);
        self.automation.controls.push((page_name.into(), more_r));
        self.said(page_name);
        let turn_page = kit::button(p, ctx, more_r, page_name, true);
        fy += 22.0 * k;
        let label_w = 70.0 * k;
        let field = |fy: f32| Rect::new(fx + label_w, fy, (fw - label_w).min(240.0 * k), 24.0 * k);
        let mut changed: Option<RuleView> = None;
        if self.automation.rule_more {
            fy = self.rule_manner(p, ctx, &rule, Rect::new(fx, fy, fw, 0.0), &mut changed);
        } else {
            // Priority.
            p.text(&small, fx, fy + 5.0 * k, "Priority");
            self.said("Priority");
            // A priority past the editor's steps (typed in the Monsters window) is shown as it
            // is, one step past them.
            let higher = rule.priority.to_string();
            let mut steps = PRIORITIES.to_vec();
            if rule.priority > 4 {
                steps.push(&higher);
            }
            let pi = usize::try_from(rule.priority + 1)
                .unwrap_or(0)
                .min(steps.len() - 1);
            let pr = field(fy);
            self.automation.controls.push(("Priority".into(), pr));
            self.said(steps[pi]);
            if let Some(n) = kit::stepper(p, ctx, pr, &steps, pi) {
                let mut r = rule.clone();
                r.priority = if n < PRIORITIES.len() {
                    i32::try_from(n).unwrap_or(2) - 1
                } else {
                    rule.priority
                };
                changed = Some(r);
            }
            if ctx.input.hover(&pr) {
                self.automation_tip(
                "Priority",
                vec!["A monster of a higher priority is fought first. Leave it alone and it is never fought.".into()],
            );
            }
            fy += 30.0 * k;
            // Attack, or only debuff.
            let ar = Rect::new(fx, fy, fw, 22.0 * k);
            let ar_hit = Rect::new(fx, fy, 28.0 * k + p.measure(&text, "Attack it"), ar.h);
            self.automation.controls.push(("Attack it".into(), ar_hit));
            self.said("Attack it");
            if let Some(on) = kit::check_row(p, ctx, ar, rule.attack, &text, "Attack it") {
                let mut r = changed.clone().unwrap_or_else(|| rule.clone());
                r.attack = on;
                changed = Some(r);
            }
            if ctx.input.hover(&ar_hit) {
                self.automation_tip("Attack it", vec!["Off, it is only debuffed.".into()]);
            }
            fy += 28.0 * k;
            // Damage.
            p.text(&small, fx, fy + 5.0 * k, "Damage");
            self.said("Damage");
            let di = DAMAGES
                .iter()
                .position(|(key, _)| rule.damage.as_deref().unwrap_or("") == *key)
                .unwrap_or(0);
            let names: Vec<&str> = DAMAGES.iter().map(|(_, n)| *n).collect();
            let dr = field(fy);
            self.automation.controls.push(("Damage".into(), dr));
            self.said(names[di]);
            if let Some(n) = kit::stepper(p, ctx, dr, &names, di) {
                let mut r = changed.clone().unwrap_or_else(|| rule.clone());
                r.damage = (n > 0).then(|| DAMAGES[n].0.to_owned());
                changed = Some(r);
            }
            if ctx.input.hover(&dr) {
                self.automation_tip(
                "Damage",
                vec!["The damage type it is fought with. Picked for it takes the first one you can strike with.".into()],
            );
            }
            fy += 30.0 * k;
            // Weapon.
            p.text(&small, fx, fy + 5.0 * k, "Weapon");
            self.said("Weapon");
            let mut wnames: Vec<String> =
                vec!["As the fight says".into(), "The best of my weapons".into()];
            wnames.extend(view.weapons.iter().cloned());
            if let WeaponPick::Named(n) = &rule.weapon {
                if !wnames.iter().any(|w| w.eq_ignore_ascii_case(n)) {
                    wnames.push(n.clone());
                }
            }
            let wi = match &rule.weapon {
                WeaponPick::Default => 0,
                WeaponPick::Auto => 1,
                WeaponPick::Named(n) => wnames
                    .iter()
                    .position(|w| w.eq_ignore_ascii_case(n))
                    .unwrap_or(0),
            };
            let wrefs: Vec<&str> = wnames.iter().map(String::as_str).collect();
            let wr = field(fy);
            self.automation.controls.push(("Weapon".into(), wr));
            self.said(wrefs[wi]);
            if let Some(n) = kit::stepper(p, ctx, wr, &wrefs, wi) {
                let mut r = changed.clone().unwrap_or_else(|| rule.clone());
                r.weapon = match n {
                    0 => WeaponPick::Default,
                    1 => WeaponPick::Auto,
                    n => WeaponPick::Named(wnames[n].clone()),
                };
                changed = Some(r);
            }
            if ctx.input.hover(&wr) {
                self.automation_tip(
                    "Weapon",
                    vec![
                        "The weapon taken up to fight it. As the fight says keeps what you hold."
                            .into(),
                    ],
                );
            }
            fy += 32.0 * k;
            // Debuffs, cast first.
            p.text(&small, fx, fy, "Debuffs cast first");
            self.said("Debuffs cast first");
            fy += 18.0 * k;
            let col_w = fw / 2.0;
            let label = small.colour(ctx.colours.text());
            for (i, (key, name)) in DEBUFFS.iter().enumerate() {
                #[allow(clippy::cast_precision_loss)]
                let r = Rect::new(
                    fx + col_w * (i % 2) as f32,
                    fy + 24.0 * k * (i / 2) as f32,
                    col_w,
                    22.0 * k,
                );
                let on = rule.debuffs.iter().any(|d| d == key);
                let hit = Rect::new(r.x, r.y, 28.0 * k + p.measure(&label, name), r.h);
                self.automation
                    .controls
                    .push((format!("debuff {name}"), hit));
                self.said(name);
                if let Some(now) = kit::check_row(p, ctx, r, on, &label, name) {
                    let mut rr = changed.clone().unwrap_or_else(|| rule.clone());
                    if now {
                        rr.debuffs.push((*key).to_owned());
                    } else {
                        rr.debuffs.retain(|d| d != key);
                    }
                    changed = Some(rr);
                }
            }
            fy += 24.0 * k * 3.0 + 6.0 * k;
        }
        for l in p.wrap(&small, &rule.sentence, fw) {
            p.text(&small, fx, fy, &l);
            fy += 16.0 * k;
        }
        self.said(&rule.sentence);
        fy += 6.0 * k;
        // Test, on the monster the player has selected.
        let test = "Test the Selected Monster";
        let tr = Rect::new(
            fx,
            fy,
            kit::button_label_width(p, test) + 24.0 * k,
            24.0 * k,
        );
        self.automation.controls.push((test.into(), tr));
        self.said(test);
        if kit::button(p, ctx, tr, test, view.selected.is_some()) {
            if let Some((id, _)) = view.selected {
                self.automation
                    .combat_requests
                    .push(CombatRequest::Test(id));
            }
        }
        if ctx.input.hover(&tr) {
            self.automation_tip(
                test,
                vec![match &view.selected {
                    Some((_, n)) => format!("Says what the rules would do with {n}."),
                    None => "Select a monster first.".into(),
                }],
            );
        }
        let done = "Done";
        let dr = Rect::new(
            page.right() - kit::button_label_width(p, done) - 32.0 * k,
            by,
            kit::button_label_width(p, done) + 24.0 * k,
            24.0 * k,
        );
        self.automation.controls.push((done.into(), dr));
        self.said(done);
        if kit::button(p, ctx, dr, done, true) {
            self.automation.editing = false;
        }
        fy += 30.0 * k;
        for l in &view.tested {
            for w in p.wrap(&small, l, fw) {
                if fy + 16.0 * k > by {
                    break;
                }
                p.text(&small.colour(super::OK), fx, fy, &w);
                fy += 16.0 * k;
            }
            self.said(l);
        }
        if turn_page {
            self.automation.rule_more = !self.automation.rule_more;
        }
        if let Some(r) = changed {
            let at = self.automation.rule_at;
            if let Some(slot) = self.automation.view.combat.rules.get_mut(at) {
                *slot = r.clone();
            }
            self.automation
                .combat_requests
                .push(CombatRequest::SetRule {
                    at: Some(at),
                    rule: Box::new(r),
                });
        }
    }
}

impl Windows {
    /// The editor's second page: how the chosen rule's monster is fought, from `at` down; where
    /// it ends.
    fn rule_manner(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        rule: &RuleView,
        at: Rect,
        changed: &mut Option<RuleView>,
    ) -> f32 {
        let k = p.scale;
        let small = TextStyle::new(Family::Body, 12.0, ctx.colours.dim()).edge(ctx.colours.edge());
        let (fx, fw) = (at.x, at.w);
        let mut fy = at.y;
        let label_w = 70.0 * k;
        let damages: Vec<(&str, &str)> = std::iter::once(("", "None"))
            .chain(
                DAMAGES
                    .iter()
                    .copied()
                    .filter(|(k, _)| !k.is_empty() && *k != "nether"),
            )
            .collect();
        type Set = fn(&mut RuleView, &str);
        // A stepper's label, what it offers, what the rule has, how to set it and its tip.
        type Row<'a> = (&'a str, &'a [(&'a str, &'a str)], String, Set, &'a str);
        let rows: [Row<'_>; 5] = [
            (
                "Style",
                &STYLES,
                rule.style.clone(),
                |r, v| v.clone_into(&mut r.style),
                "The kind of weapon or magic it is fought with.",
            ),
            (
                "Height",
                &HEIGHTS,
                rule.height.clone().unwrap_or_default(),
                |r, v| r.height = (!v.is_empty()).then(|| v.to_owned()),
                "Where swings and shots at it are aimed.",
            ),
            (
                "Power",
                &POWERS,
                rule.power.clone(),
                |r, v| v.clone_into(&mut r.power),
                "The power or accuracy of swings and shots at it.",
            ),
            (
                "Vuln. too",
                &damages,
                rule.second_vulnerability.clone().unwrap_or_default(),
                |r, v| r.second_vulnerability = (!v.is_empty()).then(|| v.to_owned()),
                "A second vulnerability, cast after the first.",
            ),
            (
                "Off hand",
                &OFF_HANDS,
                rule.off_hand.clone().unwrap_or_default(),
                |r, v| r.off_hand = (!v.is_empty()).then(|| v.to_owned()),
                "What is held beside a one-handed weapon while fighting it.",
            ),
        ];
        for (label, choices, now, set, tip) in rows {
            p.text(&small, fx, fy + 5.0 * k, label);
            self.said(label);
            let mut names: Vec<String> = choices.iter().map(|(_, n)| (*n).to_owned()).collect();
            let found = choices.iter().position(|(key, _)| *key == now);
            // A value only the file can give, such as 85 percent, stays on offer.
            if found.is_none() {
                names.push(format!("{now} percent"));
            }
            let i = found.unwrap_or(names.len() - 1);
            let refs: Vec<&str> = names.iter().map(String::as_str).collect();
            let r = Rect::new(fx + label_w, fy, (fw - label_w).min(240.0 * k), 24.0 * k);
            self.automation.controls.push((label.into(), r));
            self.said(refs[i]);
            if let Some(n) = kit::stepper(p, ctx, r, &refs, i) {
                if let Some((key, _)) = choices.get(n) {
                    let mut next = changed.clone().unwrap_or_else(|| rule.clone());
                    set(&mut next, key);
                    *changed = Some(next);
                }
            }
            if ctx.input.hover(&r) {
                self.automation_tip(label, vec![tip.into()]);
            }
            fy += 29.0 * k;
        }
        let shapes = "Spell shapes (none ticked: any)";
        p.text(&small, fx, fy, shapes);
        self.said(shapes);
        fy += 18.0 * k;
        let col_w = fw / 3.0;
        let label = small.colour(ctx.colours.text());
        for (i, (key, name)) in SHAPES.iter().enumerate() {
            #[allow(clippy::cast_precision_loss)]
            let r = Rect::new(
                fx + col_w * (i % 3) as f32,
                fy + 24.0 * k * (i / 3) as f32,
                col_w,
                22.0 * k,
            );
            let on = rule.shapes.iter().any(|s| s == key);
            let hit = Rect::new(r.x, r.y, 28.0 * k + p.measure(&label, name), r.h);
            self.automation
                .controls
                .push((format!("shape {name}"), hit));
            self.said(name);
            if let Some(ticked) = kit::check_row(p, ctx, r, on, &label, name) {
                let mut next = changed.clone().unwrap_or_else(|| rule.clone());
                if ticked {
                    next.shapes.push((*key).to_owned());
                } else {
                    next.shapes.retain(|s| s != key);
                }
                *changed = Some(next);
            }
        }
        fy + 24.0 * k * 2.0 + 6.0 * k
    }
}

/// `s` with its first letter in lower case.
/// How to Fight's first line: how many monster rules, and what the rule for anything else does
/// when there is one. Never a label with nothing after it.
#[must_use]
pub fn rules_summary(rules: &[RuleView]) -> String {
    let count = match rules.iter().filter(|r| !r.name.trim().is_empty()).count() {
        0 => "No monster rules.".to_owned(),
        1 => "1 monster rule.".to_owned(),
        n => format!("{n} monster rules."),
    };
    let other = rules
        .iter()
        .find(|r| r.name.trim().is_empty())
        .map(|r| r.sentence.trim())
        .filter(|s| !s.is_empty());
    match other {
        Some(o) => format!("{count} Anything else: {}", lower_first(o)),
        None => count,
    }
}

fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_lowercase().chain(c).collect())
        .unwrap_or_default()
}
