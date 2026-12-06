//! The one table that says, for every row of RynthAi's Settings, whether Pyreal has the setting
//! behind it: [`PORTS`] lists the rows that are bound to a Pyreal setting and [`GAPS`] says, by
//! the rows' ids, what is missing for all the others. A row of neither kind is a mistake the
//! tests find; so is a bound id with no row or a gap that matches none.
//!
//! The window greys every row without a port and badges it NOT PORTED YET; the audit
//! ([`super::audit`]) lists the same table. To port a row: bind it here, and the window, its
//! counts and the audit follow.

use pyreal_plugin_api::BotFeature;
use pyreal_rynthai_panel::Setting;

use super::bind::{Bind, HuntField, LootField};
use super::{setting_rows, Row};
use crate::ui::panels::WindowId;

/// A row bound to a Pyreal setting.
#[derive(Debug, Clone, Copy)]
pub struct Port {
    /// The row's id ([`Row::id`]).
    pub id: &'static str,
    /// Where the value lives.
    pub bind: Bind,
    /// How Pyreal's setting differs from RynthAi's (units, choices left out), for the row's
    /// tooltip and the audit; empty where it is the same.
    pub note: &'static str,
    /// The dashboard's My settings entry for it, which the row can be pinned to.
    pub pin: Option<Setting>,
    /// Choices of a list that Pyreal can't do, by place, and why: greyed in the list.
    pub greyed_items: &'static [(usize, &'static str)],
}

const fn port(id: &'static str, bind: Bind, note: &'static str) -> Port {
    Port {
        id,
        bind,
        note,
        pin: None,
        greyed_items: &[],
    }
}

/// A row that is one of the dashboard's own settings: it can be pinned to My settings.
const fn pinned(id: &'static str, s: Setting, note: &'static str) -> Port {
    Port {
        id,
        bind: Bind::Setting(s),
        note,
        pin: Some(s),
        greyed_items: &[],
    }
}

const NO_ALL_CORPSES: &[(usize, &str)] = &[(
    2,
    "Pyreal loots your own kills or your fellowship's. It has no choice to loot every corpse.",
)];

const METRES: &str = "Pyreal keeps whole metres: a yard here is 0.9144 of one.";
const COMBAT_METRES: &str = "RynthAi's combat \"yards\" are the game's metres, as Pyreal's are.";

/// Every row that is bound to a Pyreal setting.
pub static PORTS: &[Port] = &[
    // General.
    port(
        "general/starting-up/hunt-on-login",
        Bind::Hunt(HuntField::OnLogin),
        "Where to Hunt's On Login: an area hunt with Auto-Combat starts at login.",
    ),
    port(
        "general/safety-stops/stop-macro-on-death",
        Bind::StopOnDeath,
        "Staying Safe's After a death: Stop. Off picks \"Rebuff, go back and take the corpse back\".",
    ),
    // Recharge.
    pinned("recharge/in-combat-target-within-monster-range/heal-at", Setting::HealAt, ""),
    pinned("recharge/in-combat-target-within-monster-range/re-stam-at", Setting::RestamAt, ""),
    pinned("recharge/in-combat-target-within-monster-range/re-stam-to", Setting::RestamTo, ""),
    pinned("recharge/in-combat-target-within-monster-range/get-mana-at", Setting::GetManaAt, ""),
    pinned("recharge/idle-top-off-no-targets-in-range/top-hp", Setting::TopHp, ""),
    pinned("recharge/idle-top-off-no-targets-in-range/top-stam", Setting::TopStam, ""),
    pinned("recharge/idle-top-off-no-targets-in-range/top-mana", Setting::TopMana, ""),
    pinned("recharge/kits-potions/emergency-heal-at", Setting::EmergencyHealAt, ""),
    pinned("recharge/kits-potions/stamina-to-health-at", Setting::StaminaToHealthAt, ""),
    pinned(
        "recharge/kits-potions/stamina-to-health-min-stamina",
        Setting::StaminaToHealthStamina,
        "",
    ),
    // Spell Combat.
    pinned(
        "spell-combat/blast-spell-override/blast-range-yd",
        Setting::Blast,
        COMBAT_METRES,
    ),
    port(
        "spell-combat/attack-spell-shapes-default-monster/per-monster",
        Bind::Open(WindowId::Monsters),
        "Opens Pyreal's Monsters window.",
    ),
    // Ranges.
    pinned("ranges/standard-ranges-yards/monster-range", Setting::MonsterRange, COMBAT_METRES),
    pinned("ranges/standard-ranges-yards/ring-range", Setting::RingRange, COMBAT_METRES),
    pinned("ranges/corpse-acquisition-yards/corpse-max-yd", Setting::CorpseRange, METRES),
    // Navigation.
    pinned(
        "navigation/top/nav-point-reach-yd",
        Setting::NavReach,
        "A tenth of a metre at the least, as the dashboard sets it.",
    ),
    port(
        "navigation/outdoor-hunt/hunt-range-yd",
        Bind::Hunt(HuntField::Range),
        "Where to Hunt's range, whole metres (RynthAi's yards are the game's metres).",
    ),
    port(
        "navigation/outdoor-hunt/hunt-radius-yd",
        Bind::Hunt(HuntField::Radius),
        "Where to Hunt's radius, whole metres; 0 is anywhere.",
    ),
    port(
        "navigation/outdoor-hunt/go-for",
        Bind::Hunt(HuntField::Pick),
        "",
    ),
    // Buffing.
    port(
        "buffing/top/enable-buffing",
        Bind::Feature(BotFeature::SelfBuff),
        "Auto-Buff's switch.",
    ),
    // Looting.
    port(
        "looting/top/loot-profile",
        Bind::Loot(LootField::Profile),
        "The first choice is Pyreal's Keep marks only, with no profile.",
    ),
    port(
        "looting/top/enable-looting",
        Bind::Feature(BotFeature::Loot),
        "Auto-Loot's switch.",
    ),
    port(
        "looting/top/loot-nearby-chests",
        Bind::Loot(LootField::Chests),
        "Auto-Loot's Open and loot chests too.",
    ),
    Port {
        id: "looting/corpse-ownership/loot-from",
        bind: Bind::Loot(LootField::Fellows),
        note: "My Kills Only and Fellowship Kills are Auto-Loot's Loot your fellows' kills too.",
        pin: None,
        greyed_items: NO_ALL_CORPSES,
    },
    // Inventory.
    port(
        "inventory/salvage/combine-salvage-bags",
        Bind::Loot(LootField::CombineBags),
        "Auto-Loot's Combine salvage bags of one material.",
    ),
];

/// What the rows under `prefix` (an id or the start of ids) lack in Pyreal.
#[derive(Debug, Clone, Copy)]
pub struct Gap {
    pub prefix: &'static str,
    /// The feature to build, for the audit's list of what to build next.
    pub group: &'static str,
    /// What is missing, in a sentence: the badge's tooltip.
    pub missing: &'static str,
}

const fn gap(prefix: &'static str, group: &'static str, missing: &'static str) -> Gap {
    Gap {
        prefix,
        group,
        missing,
    }
}

/// What is missing for every row without a port; the first prefix that starts a row's id says.
pub static GAPS: &[Gap] = &[
    // Interface.
    gap(
        "interface/look/",
        "Theme and colours",
        "Pyreal has its fixed colour schemes under Pyreal Options, but no RynthCore theme list, saved schemes or per-colour pickers.",
    ),
    gap(
        "interface/text-size-in-game-panels/",
        "Text size per panel",
        "Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel.",
    ),
    gap(
        "interface/rynthcore-toolbar/",
        "RynthCore toolbar",
        "Pyreal has no RynthCore icon bar, so there is no size, row or icon count to set.",
    ),
    gap(
        "interface/hide-the-game-s-own/",
        "Hiding the retail interface",
        "Pyreal draws its own interface in place of the retail one; it has no switch to hide single retail pieces or to turn its loot window on and off.",
    ),
    gap(
        "interface/your-vitals/",
        "RynthVision nameplates",
        "These belong to the RynthVision plugin, which Pyreal doesn't have; its health bars are set under Pyreal Options.",
    ),
    gap(
        "interface/chat-windows/",
        "Chat window minimal mode",
        "Pyreal's chat windows have no minimal mode that hides their tabs and frame.",
    ),
    gap(
        "interface/in-the-retail-toolbar-s-place/",
        "RynthCore toolbar windows",
        "These are RynthCore's own windows (shortcut bars, selection, day/night timer, spell bar), which Pyreal doesn't have.",
    ),
    gap(
        "interface/window-layout/",
        "Window layout memory",
        "Pyreal remembers its windows' places itself, but has no per-character layout switch, layout for new characters or bring-back button to bind these to.",
    ),
    // Game Client.
    gap(
        "game-client/game-window/",
        "Game window",
        "Pyreal is its own window and has no Asheron's Call client window, so there is no borderless mode or saved game window position to set.",
    ),
    gap(
        "game-client/performance/",
        "Frame limit and video patch",
        "Pyreal has no frame limit or background-drawing patch of RynthCore's kind; its graphics options are under Pyreal Options.",
    ),
    gap(
        "game-client/disconnects-and-updates/",
        "Disconnect and reload handling",
        "Pyreal has no close-on-disconnect or held-reload behaviour (there is no RynthCore engine reload).",
    ),
    gap(
        "game-client/server/",
        "Server pick",
        "Pyreal picks its server on the connect screen; this list of servers and settings plugins is RynthCore's.",
    ),
    // Hotkeys.
    gap(
        "hotkeys/top/",
        "Hotkeys editor",
        "Pyreal binds keys on its own Key Bindings page (Pyreal Options), a different list of actions; RynthAi's hotkey list and the Insert UI toggle have no equal.",
    ),
    // General.
    gap(
        "general/starting-up/",
        "Login behaviour",
        "Pyreal has no setting to start the macro or a patrol at login, to resume a meta after a reload or to yield to VTank.",
    ),
    gap(
        "general/between-fights/",
        "Idle peace mode and re-arming",
        "Pyreal's Auto-Combat has no peace mode when idle or put-weapons-back after heals.",
    ),
    gap(
        "general/safety-stops/",
        "Safety stops",
        "Pyreal has no setting to escape acid and lava, leave the game on death, stop on missing components or a full pack, or warn about components.",
    ),
    gap(
        "general/on-death/",
        "Recall on death",
        "The window can't set Keep Hunting's recall after a death yet (the engine keeps recall_after_death, recall_spell and recall_item).",
    ),
    gap(
        "general/fellowship/",
        "Fellowship management",
        "Pyreal has no automatic fellowship management.",
    ),
    gap(
        "general/server-features/",
        "Vaulted dungeons",
        "Pyreal has no vaulted dungeon feature.",
    ),
    // Recharge.
    gap(
        "recharge/kits-potions/",
        "Kits and potions",
        "The window can't set potion use, field rations, kit modes or kit success yet (the engine keeps min_chance for kits).",
    ),
    // Combat.
    gap(
        "combat/attack-power-height/",
        "Attack power and height",
        "The window can't set power, height or the Dirty Fighting rotation yet (the engine keeps power, height, missile_power, missile_height and dirty_fighting).",
    ),
    gap(
        "combat/variable-power-monster-rules/",
        "Variable power",
        "The window can't set the variable power range yet (the engine keeps variable_power_min and variable_power_max).",
    ),
    gap(
        "combat/targeting/",
        "Targeting",
        "The window can't set targeting yet (the engine keeps ranking, target_lock, selected_first and give_up_seconds); Pyreal has no melee-through-walls, debuff-all or blacklist settings.",
    ),
    gap(
        "combat/weapon-swaps/",
        "Weapon swaps",
        "Pyreal has no weakness swap gain, swap settle time or dual-wield preference; it keeps a weapon under a target health percent, which the window can't set yet.",
    ),
    gap(
        "combat/line-of-sight/",
        "Line of sight and arcs",
        "Pyreal has no raycasting line of sight or missile arc settings to bind.",
    ),
    gap(
        "combat/hitting-the-environment/",
        "Environment hits",
        "Pyreal has no response to missiles or spells hitting the environment.",
    ),
    gap(
        "combat/missile-ammo-crafting/",
        "Missile ammo crafting",
        "Pyreal does not craft missile ammunition.",
    ),
    gap(
        "combat/pull-away-kite/",
        "Pull away (kite)",
        "Pyreal has these on the Monsters window's DEFAULT page; the window can't set them yet.",
    ),
    gap(
        "combat/native-attack-and-pets/use-native-attack",
        "Native attack",
        "Pyreal has no switch for the game's own attack.",
    ),
    gap(
        "combat/native-attack-and-pets/",
        "Summoning pets",
        "Pyreal has these on the Monsters window's DEFAULT page; the window can't set them yet.",
    ),
    // Spell Combat.
    gap(
        "spell-combat/attack-spell-shapes-default-monster/",
        "Default attack spell shapes",
        "Pyreal chooses a spell's shape by its monster rules and weakness; it has no default shape switches to bind.",
    ),
    gap(
        "spell-combat/casting/",
        "Spell casting options",
        "Pyreal has no attack spell delay, dispel self, dispel items or mana charge options.",
    ),
    gap(
        "spell-combat/ring-spell-override/",
        "Ring, blast and wall overrides",
        "The window can't set the ring, blast or wall target counts and the wall range yet (the engine keeps ring_targets, blast_targets, wall_range and wall_targets).",
    ),
    gap(
        "spell-combat/blast-spell-override/",
        "Ring, blast and wall overrides",
        "The window can't set the ring, blast or wall target counts and the wall range yet (the engine keeps ring_targets, blast_targets, wall_range and wall_targets).",
    ),
    gap(
        "spell-combat/wall-spell-override/",
        "Ring, blast and wall overrides",
        "The window can't set the ring, blast or wall target counts and the wall range yet (the engine keeps ring_targets, blast_targets, wall_range and wall_targets).",
    ),
    gap(
        "spell-combat/spell-difficulty-min-buffed-skill/",
        "Spell difficulty tiers",
        "Pyreal picks spell levels by its own rules; it has no minimum buffed skill per level to set.",
    ),
    // Ranges.
    gap(
        "ranges/standard-ranges-yards/approach-range",
        "Approach range",
        "Pyreal has no approach range (RynthAi's own engine leaves it unread).",
    ),
    gap(
        "ranges/standard-ranges-yards/",
        "Disengage range",
        "The window can't set the disengage range yet (the engine keeps it as disengage).",
    ),
    gap(
        "ranges/corpse-acquisition-yards/",
        "Corpse minimum range",
        "Pyreal has a corpse range (the maximum) but no minimum.",
    ),
    // Navigation.
    gap(
        "navigation/top/",
        "Navigation priority",
        "Pyreal has no priority boost for navigation.",
    ),
    gap(
        "navigation/nav-marker-display/",
        "Nav marker display",
        "Pyreal's Options has Navigation Markers (on or off and how far); breadcrumbs, thickness, height, slope, passability, labels and the guide line have no setting.",
    ),
    gap(
        "navigation/navmesh-view/",
        "Navmesh view",
        "Pyreal has no navmesh and no RynthNav to draw one.",
    ),
    gap(
        "navigation/doors/",
        "Opening doors on a route",
        "Pyreal has no door opening or unlocking while it navigates.",
    ),
    gap(
        "navigation/getting-back-on-route/",
        "Rejoining a route",
        "Pyreal has no setting for where to rejoin a route.",
    ),
    gap(
        "navigation/dungeon-patrol/",
        "Dungeon patrol",
        "Pyreal's dungeon patrol is not in the window yet: its Roam an Area visits a dungeon's rooms by its own rules, with no coverage, sight, dead end or wall settings.",
    ),
    gap(
        "navigation/steering/",
        "Steering tuning",
        "Pyreal steers by its own movement code, with no turn angles, dead zone, lookahead or turn rate to set.",
    ),
    gap(
        "navigation/tier-2-tuning/",
        "Tier 2 movement",
        "Pyreal has no second movement tier (RynthAi's engine leaves these unread).",
    ),
    // Buffing.
    gap(
        "buffing/top/buff-profiles",
        "Buff profiles",
        "Pyreal picks a buff profile under Loaded files (the RynthAi panel); there is no Spells window button to open it.",
    ),
    gap(
        "buffing/top/buffs-left-out",
        "Buffs left out",
        "Pyreal has no list of the buffs the character can't use.",
    ),
    gap(
        "buffing/top/",
        "Buffing options",
        "The window can't set Auto-Buff's timing and options yet (the engine keeps rebuff_minutes, refresh_minutes, cast_over_item_buffs and idle_minutes); Pyreal has no spell interval or buff item switch.",
    ),
    gap(
        "buffing/protections-untick-to-skip/",
        "Buffs to skip",
        "Pyreal skips buffs by its buff profile. It has no tick for each protection.",
    ),
    gap(
        "buffing/banes-untick-to-skip/",
        "Buffs to skip",
        "Pyreal skips buffs by its buff profile. It has no tick for each bane.",
    ),
    gap(
        "buffing/buff-difficulty-min-buffed-skill/",
        "Spell difficulty tiers",
        "Pyreal picks buff levels by its own rules; it has no minimum buffed skill per level to set.",
    ),
    // Looting.
    gap(
        "looting/top/",
        "Looting options",
        "Pyreal has no loot mode, rare-only corpses, chest handling with the macro off, relock wait, jump or ground looting settings, and no loot priority boost.",
    ),
    gap(
        "looting/loot-by-name/",
        "Loot by name",
        "Pyreal has no list of names to open or pick up.",
    ),
    gap(
        "looting/corpse-ownership/",
        "Your own corpse",
        "Pyreal has no recover-corpse or travel-back settings or the corpse commands behind these buttons.",
    ),
    gap(
        "looting/loot-timers-ms/",
        "Loot timers",
        "Pyreal paces its looting itself; it has no timers to set.",
    ),
    // Inventory.
    gap(
        "inventory/ac-s-own-bags/",
        "AC's own bags",
        "Pyreal has its own pack windows, with no retail bags to switch to.",
    ),
    gap(
        "inventory/packs/",
        "Autostack and autocram",
        "Pyreal's Tidy sorts the packs, but has no autostack or autocram switches or floating inventory HUDs.",
    ),
    gap(
        "inventory/aetheria/",
        "Aetheria unboxing",
        "Pyreal has no automatic Aetheria unboxing.",
    ),
    gap(
        "inventory/salvage/",
        "Salvage options",
        "Pyreal has no setting to combine bags during salvage or to salvage without the panel.",
    ),
    gap(
        "inventory/salvage-timers-ms-first-fast/",
        "Salvage timers",
        "Pyreal paces its salvaging itself; it has no timers to set.",
    ),
    gap(
        "inventory/giving-and-trading/",
        "Give interval",
        "Pyreal has no give queue interval to set.",
    ),
    gap(
        "inventory/item-info/",
        "Item info",
        "Pyreal's assess-on-hover options are under Pyreal Options; this describe-on-select switch and its options have no setting.",
    ),
    // Vendoring.
    gap(
        "vendoring/autovendor/",
        "AutoVendor",
        "Pyreal's Auto-Sell makes vendor trips by its own rules; it has no AutoVendor switch with test mode, buy and sell halves or merchant info.",
    ),
    gap(
        "vendoring/ub-vendor-open/",
        "Vendor open retries",
        "Pyreal opens vendors itself, with no tries or wait to set.",
    ),
    // Diagnostics.
    gap(
        "diagnostics/logging-debugging/",
        "Logging",
        "Pyreal logs through its own log files; it has no debug-to-chat switch, daily RynthAi log or log folder buttons.",
    ),
    gap(
        "diagnostics/trace-per-category/",
        "Trace categories",
        "Pyreal has no per-category trace levels.",
    ),
    gap(
        "diagnostics/ui-frame-cost/",
        "UI frame cost log",
        "Pyreal's Client Monitor shows frame times; it has no slow-frame log with a threshold.",
    ),
];

/// What the window knows of one row.
#[derive(Debug, Clone, Copy)]
pub enum Status {
    Ported(&'static Port),
    Missing(&'static Gap),
}

/// The port of the row `id`, if it has one.
#[must_use]
pub fn port_of(id: &str) -> Option<&'static Port> {
    PORTS.iter().find(|p| p.id == id)
}

/// What the table says of row `id`: its port, or what is missing; none for an id no row has a
/// place in.
#[must_use]
pub fn status(id: &str) -> Option<Status> {
    if let Some(p) = port_of(id) {
        return Some(Status::Ported(p));
    }
    GAPS.iter()
        .find(|g| id.starts_with(g.prefix))
        .map(Status::Missing)
}

/// How many rows of a tab are ported, and how many it has.
#[must_use]
pub fn counts(tab: &super::Tab) -> (usize, usize) {
    let rows = tab.rows.iter().filter(|r| r.is_setting());
    let total = rows.clone().count();
    let ported = rows.filter(|r| port_of(r.id).is_some()).count();
    (ported, total)
}

/// How many rows are ported, and how many there are, in every tab.
#[must_use]
pub fn totals() -> (usize, usize) {
    super::tabs().iter().map(counts).fold((0, 0), |(a, b), (p, t)| (a + p, b + t))
}

/// Whether `row` is ported.
#[must_use]
pub fn is_ported(row: &Row) -> bool {
    row.is_setting() && port_of(row.id).is_some()
}

/// Every row with no port and no gap to say what is missing, and every port and gap that fits no
/// row: what the tests keep empty.
#[must_use]
pub fn mistakes() -> Vec<String> {
    let mut out = Vec::new();
    for (_, r) in setting_rows() {
        if status(r.id).is_none() {
            out.push(format!("{} has neither a port nor a gap", r.id));
        }
    }
    for p in PORTS {
        if !setting_rows().any(|(_, r)| r.id == p.id) {
            out.push(format!("port {} fits no row", p.id));
        }
        if PORTS.iter().filter(|q| q.id == p.id).count() > 1 {
            out.push(format!("port {} is listed twice", p.id));
        }
    }
    for g in GAPS {
        if !setting_rows().any(|(_, r)| r.id.starts_with(g.prefix) && port_of(r.id).is_none()) {
            out.push(format!("gap {} fits no unported row", g.prefix));
        }
    }
    out
}
