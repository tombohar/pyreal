# pyreal-rynthai-panel

RynthAi's dashboard (RynthSuite `rc/2026.11.next` at `88a02e28`,
`Plugins/RynthCore.Plugin.RynthAi/Dashboard/InstrumentDashboard.cs`) drawn with the client's
widget kit, in the colours of the skin in use. Horizon opens it as the **RynthAi** window
(Character menu, after Automation), an ordinary kit window that opens docked.

The panel reads a `View` and gives back `Request`s. Horizon's host
(`horizon/src/ui/panels/rynthai.rs`) fills the view from the Automation window's view and the
game, and turns the requests into the Automation window's requests and Pyreal's own windows.

## Left out on purpose

- RynthAi's vitals bars, its target health bar and the header buttons that toggle them. The
  Mini Remote's target shows a name with no health bar for the same reason.
- RynthAi versions of the windows the launchers open: each opens Pyreal's own window.

## Controls with nothing behind them in Pyreal

Each is drawn, greyed, and its tooltip says "Not in Pyreal yet". Clicking it asks for nothing.

| Where | Control | Why |
|---|---|---|
| Keys | Force rebuff | Auto-Buff recasts each buff before it ends but has no "recast all now". |
| Launchers | Lua | No Lua scripts window. |
| Launchers | Patrol (click) | No separate patrol. Auto-Combat's Roam an Area (the Hunt key) visits a dungeon's rooms. Right-click still opens the Patrol drawer. |
| Launchers | Map, right-click (ACMAPS) | No ACMAPS maps. |
| Options | Find a feature, Classic look | No search window and no tabbed RynthAi look. |
| Options | Pop out | The window opens docked. Popping out comes with the undock work on another branch. |
| Options | Fight the monster I select, Debuff every monster first | No such Auto-Combat switches. |
| Options | No recharge for now, Active gear, ACMAPS maps, Timed commands, Dirty Fighting heights, Clear busy | Not in Pyreal. |
| Options | Command buttons, Trade shop | Backed: they open the Automation window's tabs. |
| Character menu | Quest Timers, Pets, Crafting, Global Inventory | No such windows. |
| Character menu | Item Count, Characters | Not mapped to a window yet. |
| Ranges | Monster range, Nav point reach, Ring range, Approach range, Blast | No such settings in Automation. |
| Ranges | Corpse range | Backed: Auto-Loot's range (metres shown as yards). |
| Loaded files | Profile, Buffs, Layout rows | No settings profiles, buff profiles or named layouts. |
| Loaded files | Loot mode star | No rares-only loot mode. |
| Loaded files | Save, Save As, New, Rename, Move to Deleted | Not offered for these files. |
| Loaded files | Open folder, Reload | Backed for Meta only. |
| Patrol | Start patrol, all Patrol settings, hazard cells, recorded hazards | Roam an Area has its own radius and revisit settings, not RynthAi's. |
| Mini Remote | Item slots, Rebuff, Full CFB, Translate | Not in Pyreal. |
| My settings | Rows of the settings above | Greyed as in their own drawer. |

## Where the panel and RynthAi differ

- **Ranges, Patrol and My settings rows.** RynthCore draws these from its Settings panel. Here
  they are the kit's own sliders, steppers and boxes, so they look like Pyreal's settings.
- **Activity line.** RynthAi names the activity holding the turn. Pyreal's view has no such
  field, so the host takes the first running feature in this order: Auto-Heal, Combat, Loot,
  Auto-Buff, route, roam, Follow, Auto-Sell. "Healing", "Restoring mana" and "Restoring stamina"
  come from Auto-Heal's own line.
- **RUN.** Pyreal's features run as soon as they are switched on, so RUN pauses and resumes the
  run. With nothing on it is greyed.
- **Keys.** Navigation is Auto-Combat's route (Follow a Route). Hunt is Roam an Area. Meta is the
  Metas tab's switch. Sort is the Loot Sorting setting.
- **Right-clicks.** They open the Automation window on the matching tab (Auto-Combat for Combat
  and Navigation, Play Assistance for Buffing and Looting, Metas for Meta).
- **Nav and Loot priority looks.** The green-trail and gold-chest looks are never shown. Pyreal
  has no "boost priority" switches.
- **File lists.** The Nav, Loot and Meta lists (and the Mini Remote's Loot list) open on a search
  box, which has the keyboard, over the files in alphabetical order with "(none)" first. Typing
  cuts the list, Enter picks the first left, Escape closes it. RynthAi's lists have no search.
- **Popups.** An open list or menu is over everything of the panel. Under it, nothing lights,
  shows a tooltip, takes a click or scrolls, and while it is open only its own tooltips show.
- **Drawers at the screen's edge.** The dashboard never moves when a drawer opens. Against the
  screen's edge, the drawer reaches past it.
- **Footer version.** It reads "Pyreal" and the client's version.
- **Window chrome.** None, as in RynthAi. The panel stands bare on its own ground, in the skin's
  colours, with its drawer tabs and drawers attached:
  - drag the header to move it, or lock it with the lock chip;
  - close it with the X, or with the Character menu's RynthAi entry, which toggles it;
  - it stays on the screen, and where it was left is saved with its prefs.

  It is still an ordinary window of the interface, so it docks by default and can pop out once
  undocking lands. To put the interface's standard frame and title bar round it instead, set
  `FRAMED` to `true` in `horizon/src/ui/panels/rynthai.rs`. Nothing else needs to change.
