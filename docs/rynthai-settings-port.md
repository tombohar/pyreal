# RynthAi's Settings in Pyreal

Written by the `rynth_settings` window's audit from the tables the window draws from, so it matches the window: do not edit it by hand. A row is ported when it is bound to a Pyreal setting that the window reads and writes live; every other row is drawn greyed with NOT PORTED YET and the sentence below says what Pyreal is missing.

27 of 353 settings are ported; 326 are not.

| Tab | Ported | Settings |
| --- | --- | --- |
| Interface | 0 | 74 |
| Game Client | 0 | 12 |
| Hotkeys | 0 | 2 |
| General | 2 | 22 |
| Recharge | 10 | 16 |
| Combat | 0 | 49 |
| Spell Combat | 2 | 24 |
| Ranges | 3 | 6 |
| Navigation | 4 | 43 |
| Buffing | 1 | 37 |
| Looting | 4 | 31 |
| Inventory | 1 | 20 |
| Vendoring | 0 | 9 |
| Diagnostics | 0 | 8 |

## Interface (0 of 74 ported)

| Row | RynthAi type and default | Ported | Pyreal setting, or what is missing |
| --- | --- | --- | --- |
| Look: RynthAi Dashboard Look | Choice of Modern (compact), Classic (retail), default Modern (compact) | no | Pyreal has its fixed colour schemes under Pyreal Options, but no RynthCore theme list, saved schemes or per-colour pickers. |
| Look: Theme | Choice of RynthCore, (presets and saved schemes), Custom, default RynthCore | no | Pyreal has its fixed colour schemes under Pyreal Options, but no RynthCore theme list, saved schemes or per-colour pickers. |
| Look: Save colours as | Text, default empty | no | Pyreal has its fixed colour schemes under Pyreal Options, but no RynthCore theme list, saved schemes or per-colour pickers. |
| Look: Saved scheme | Button "Delete it" | no | Pyreal has its fixed colour schemes under Pyreal Options, but no RynthCore theme list, saved schemes or per-colour pickers. |
| Look: Accent | Colour, default #5BD6C8 | no | Pyreal has its fixed colour schemes under Pyreal Options, but no RynthCore theme list, saved schemes or per-colour pickers. |
| Look: Highlight | Colour, default #E8B23C | no | Pyreal has its fixed colour schemes under Pyreal Options, but no RynthCore theme list, saved schemes or per-colour pickers. |
| Look: Background | Colour, default #101820 | no | Pyreal has its fixed colour schemes under Pyreal Options, but no RynthCore theme list, saved schemes or per-colour pickers. |
| Look: Title bars | Colour, default #1A2733 | no | Pyreal has its fixed colour schemes under Pyreal Options, but no RynthCore theme list, saved schemes or per-colour pickers. |
| Look: Buttons | Colour, default #22303D | no | Pyreal has its fixed colour schemes under Pyreal Options, but no RynthCore theme list, saved schemes or per-colour pickers. |
| Look: Borders | Colour, default #3A4B5C | no | Pyreal has its fixed colour schemes under Pyreal Options, but no RynthCore theme list, saved schemes or per-colour pickers. |
| Look: Text | Colour, default #D8E1E8 | no | Pyreal has its fixed colour schemes under Pyreal Options, but no RynthCore theme list, saved schemes or per-colour pickers. |
| Look: Muted text | Colour, default #8497A8 | no | Pyreal has its fixed colour schemes under Pyreal Options, but no RynthCore theme list, saved schemes or per-colour pickers. |
| Look: Reset Colours | Button "Use RynthCore's" | no | Pyreal has its fixed colour schemes under Pyreal Options, but no RynthCore theme list, saved schemes or per-colour pickers. |
| Text Size (in-game panels): All Panels | Choice of 100%, 110%, 120%, 130%, 140%, 150%, 160%, 170%, 180%, 190%, 250%, default 100% | no | Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel. |
| Text Size (in-game panels): Size Each Panel Separately | On/off, default off | no | Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel. |
| Text Size (in-game panels): RynthAi Dashboard | Choice of 100%, 110%, 120%, 130%, 140%, 150%, 160%, 170%, 180%, 190%, 250%, default 100% | no | Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel. |
| Text Size (in-game panels): Meta | Choice of 100%, 110%, 120%, 130%, 140%, 150%, 160%, 170%, 180%, 190%, 250%, default 100% | no | Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel. |
| Text Size (in-game panels): Damage | Choice of 100%, 110%, 120%, 130%, 140%, 150%, 160%, 170%, 180%, 190%, 250%, default 100% | no | Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel. |
| Text Size (in-game panels): Settings | Choice of 100%, 110%, 120%, 130%, 140%, 150%, 160%, 170%, 180%, 190%, 250%, default 100% | no | Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel. |
| Text Size (in-game panels): Monsters | Choice of 100%, 110%, 120%, 130%, 140%, 150%, 160%, 170%, 180%, 190%, 250%, default 100% | no | Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel. |
| Text Size (in-game panels): Nav | Choice of 100%, 110%, 120%, 130%, 140%, 150%, 160%, 170%, 180%, 190%, 250%, default 100% | no | Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel. |
| Text Size (in-game panels): Items | Choice of 100%, 110%, 120%, 130%, 140%, 150%, 160%, 170%, 180%, 190%, 250%, default 100% | no | Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel. |
| Text Size (in-game panels): Lua | Choice of 100%, 110%, 120%, 130%, 140%, 150%, 160%, 170%, 180%, 190%, 250%, default 100% | no | Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel. |
| Text Size (in-game panels): Radar | Choice of 100%, 110%, 120%, 130%, 140%, 150%, 160%, 170%, 180%, 190%, 250%, default 100% | no | Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel. |
| Text Size (in-game panels): Chat Filters | Choice of 100%, 110%, 120%, 130%, 140%, 150%, 160%, 170%, 180%, 190%, 250%, default 100% | no | Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel. |
| Text Size (in-game panels): RynthNav | Choice of 100%, 110%, 120%, 130%, 140%, 150%, 160%, 170%, 180%, 190%, 250%, default 100% | no | Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel. |
| Text Size (in-game panels): Vision | Choice of 100%, 110%, 120%, 130%, 140%, 150%, 160%, 170%, 180%, 190%, 250%, default 100% | no | Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel. |
| Text Size (in-game panels): Status | Choice of 100%, 110%, 120%, 130%, 140%, 150%, 160%, 170%, 180%, 190%, 250%, default 100% | no | Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel. |
| Text Size (in-game panels): Log | Choice of 100%, 110%, 120%, 130%, 140%, 150%, 160%, 170%, 180%, 190%, 250%, default 100% | no | Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel. |
| Text Size (in-game panels): Tracker | Choice of 100%, 110%, 120%, 130%, 140%, 150%, 160%, 170%, 180%, 190%, 250%, default 100% | no | Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel. |
| RynthCore Toolbar: Toolbar | Choice of 100%, 110%, 120%, 130%, 140%, 150%, 160%, 170%, 180%, 190%, 250%, default 100% | no | Pyreal has no RynthCore icon bar, so there is no size, row or icon count to set. |
| RynthCore Toolbar: Toolbar Rows | Choice of 1, 2, 3, 4, 5, 6, default 1 | no | Pyreal has no RynthCore icon bar, so there is no size, row or icon count to set. |
| RynthCore Toolbar: Toolbar Icons Per Row | Choice of 30 choices, default No limit | no | Pyreal has no RynthCore icon bar, so there is no size, row or icon count to set. |
| Hide The Game's Own: Hide retail radar | On/off, default off | no | Pyreal draws its own interface in place of the retail one; it has no switch to hide single retail pieces or to turn its loot window on and off. |
| Hide The Game's Own: Hide retail power bar | On/off, default off | no | Pyreal draws its own interface in place of the retail one; it has no switch to hide single retail pieces or to turn its loot window on and off. |
| Hide The Game's Own: Hide retail vitals bar | On/off, default off | no | Pyreal draws its own interface in place of the retail one; it has no switch to hide single retail pieces or to turn its loot window on and off. |
| Hide The Game's Own: Hide retail toolbar | On/off, default off | no | Pyreal draws its own interface in place of the retail one; it has no switch to hide single retail pieces or to turn its loot window on and off. |
| Hide The Game's Own: Hide retail spell bar | On/off, default off | no | Pyreal draws its own interface in place of the retail one; it has no switch to hide single retail pieces or to turn its loot window on and off. |
| Hide The Game's Own: Rynth loot window | On/off, default off | no | Pyreal draws its own interface in place of the retail one; it has no switch to hide single retail pieces or to turn its loot window on and off. |
| Hide The Game's Own: Hide AC's loot window | On/off, default off | no | Pyreal draws its own interface in place of the retail one; it has no switch to hide single retail pieces or to turn its loot window on and off. |
| Hide The Game's Own: AC's own bags | Button "Use AC's bags" | no | Pyreal draws its own interface in place of the retail one; it has no switch to hide single retail pieces or to turn its loot window on and off. |
| Your Vitals: Show Target Stamina / Mana | On/off, default off | no | These belong to the RynthVision plugin, which Pyreal doesn't have; its health bars are set under Pyreal Options. |
| Your Vitals: Lock your vitals plate | On/off, default on | no | These belong to the RynthVision plugin, which Pyreal doesn't have; its health bars are set under Pyreal Options. |
| Your Vitals: Grey out what debuffs take | On/off, default off | no | These belong to the RynthVision plugin, which Pyreal doesn't have; its health bars are set under Pyreal Options. |
| Chat Windows: Minimal Mode: Every Chat Window | On/off, default off | no | Pyreal's chat windows have no minimal mode that hides their tabs and frame. |
| Chat Windows: Minimal Mode: Main Chat | On/off, default off | no | Pyreal's chat windows have no minimal mode that hides their tabs and frame. |
| Chat Windows: Minimal Mode: Chat 2 | On/off, default off | no | Pyreal's chat windows have no minimal mode that hides their tabs and frame. |
| Chat Windows: Minimal Mode: Chat 3 | On/off, default off | no | Pyreal's chat windows have no minimal mode that hides their tabs and frame. |
| Chat Windows: Minimal Mode: Chat 4 | On/off, default off | no | Pyreal's chat windows have no minimal mode that hides their tabs and frame. |
| Chat Windows: Minimal Mode: Chat 5 | On/off, default off | no | Pyreal's chat windows have no minimal mode that hides their tabs and frame. |
| Chat Windows: Minimal Mode: Chat 6 | On/off, default off | no | Pyreal's chat windows have no minimal mode that hides their tabs and frame. |
| Chat Windows: Minimal Mode: Chat 7 | On/off, default off | no | Pyreal's chat windows have no minimal mode that hides their tabs and frame. |
| In The Retail Toolbar's Place: Shortcut bar | On/off, default off | no | These are RynthCore's own windows (shortcut bars, selection, day/night timer, spell bar), which Pyreal doesn't have. |
| In The Retail Toolbar's Place: Shortcut bar size | Choice of Text size, 30%, 50%, 70%, 85%, 100%, 125%, 150%, 200%, 250%, default Text size | no | These are RynthCore's own windows (shortcut bars, selection, day/night timer, spell bar), which Pyreal doesn't have. |
| In The Retail Toolbar's Place: Game panel buttons | On/off, default off | no | These are RynthCore's own windows (shortcut bars, selection, day/night timer, spell bar), which Pyreal doesn't have. |
| In The Retail Toolbar's Place: Game panel buttons size | Choice of Text size, 30%, 50%, 70%, 85%, 100%, 125%, 150%, 200%, 250%, default Text size | no | These are RynthCore's own windows (shortcut bars, selection, day/night timer, spell bar), which Pyreal doesn't have. |
| In The Retail Toolbar's Place: Selection | On/off, default off | no | These are RynthCore's own windows (shortcut bars, selection, day/night timer, spell bar), which Pyreal doesn't have. |
| In The Retail Toolbar's Place: Selection size | Choice of Text size, 30%, 50%, 70%, 85%, 100%, 125%, 150%, 200%, 250%, default Text size | no | These are RynthCore's own windows (shortcut bars, selection, day/night timer, spell bar), which Pyreal doesn't have. |
| In The Retail Toolbar's Place: Day/Night timer | On/off, default off | no | These are RynthCore's own windows (shortcut bars, selection, day/night timer, spell bar), which Pyreal doesn't have. |
| In The Retail Toolbar's Place: Day/Night timer size | Choice of Text size, 30%, 50%, 70%, 85%, 100%, 125%, 150%, 200%, 250%, default Text size | no | These are RynthCore's own windows (shortcut bars, selection, day/night timer, spell bar), which Pyreal doesn't have. |
| In The Retail Toolbar's Place: Spell bar | On/off, default off | no | These are RynthCore's own windows (shortcut bars, selection, day/night timer, spell bar), which Pyreal doesn't have. |
| In The Retail Toolbar's Place: Shortcut bar 2 | On/off, default off | no | These are RynthCore's own windows (shortcut bars, selection, day/night timer, spell bar), which Pyreal doesn't have. |
| In The Retail Toolbar's Place: Shortcut bar 2 size | Choice of Text size, 30%, 50%, 70%, 85%, 100%, 125%, 150%, 200%, 250%, default Text size | no | These are RynthCore's own windows (shortcut bars, selection, day/night timer, spell bar), which Pyreal doesn't have. |
| In The Retail Toolbar's Place: Shortcut bar 3 | On/off, default off | no | These are RynthCore's own windows (shortcut bars, selection, day/night timer, spell bar), which Pyreal doesn't have. |
| In The Retail Toolbar's Place: Shortcut bar 3 size | Choice of Text size, 30%, 50%, 70%, 85%, 100%, 125%, 150%, 200%, 250%, default Text size | no | These are RynthCore's own windows (shortcut bars, selection, day/night timer, spell bar), which Pyreal doesn't have. |
| In The Retail Toolbar's Place: Shortcut bar 4 | On/off, default off | no | These are RynthCore's own windows (shortcut bars, selection, day/night timer, spell bar), which Pyreal doesn't have. |
| In The Retail Toolbar's Place: Shortcut bar 4 size | Choice of Text size, 30%, 50%, 70%, 85%, 100%, 125%, 150%, 200%, 250%, default Text size | no | These are RynthCore's own windows (shortcut bars, selection, day/night timer, spell bar), which Pyreal doesn't have. |
| Window Layout: Remember Open Windows and Positions | On/off, default on | no | Pyreal remembers its windows' places itself, but has no per-character layout switch, layout for new characters or bring-back button to bind these to. |
| Window Layout: Panel Layout Per Character | On/off, default on | no | Pyreal remembers its windows' places itself, but has no per-character layout switch, layout for new characters or bring-back button to bind these to. |
| Window Layout: Layout for New Characters | Button "Use this character's" | no | Pyreal remembers its windows' places itself, but has no per-character layout switch, layout for new characters or bring-back button to bind these to. |
| Window Layout: Reset This Character's Layout | Button "Reset..." | no | Pyreal remembers its windows' places itself, but has no per-character layout switch, layout for new characters or bring-back button to bind these to. |
| Window Layout: Pop-outs Return to Their Last Spot | On/off, default on | no | Pyreal remembers its windows' places itself, but has no per-character layout switch, layout for new characters or bring-back button to bind these to. |
| Window Layout: Bring Windows Back | Button "Bring here" | no | Pyreal remembers its windows' places itself, but has no per-character layout switch, layout for new characters or bring-back button to bind these to. |
| Window Layout: Save Layout Now | Button "Save" | no | Pyreal remembers its windows' places itself, but has no per-character layout switch, layout for new characters or bring-back button to bind these to. |

## Game Client (0 of 12 ported)

| Row | RynthAi type and default | Ported | Pyreal setting, or what is missing |
| --- | --- | --- | --- |
| Game Window: Borderless Windowed | On/off, default off | no | Pyreal is its own window and has no Asheron's Call client window, so there is no borderless mode or saved game window position to set. |
| Game Window: Remember Game Window Position | On/off, default off | no | Pyreal is its own window and has no Asheron's Call client window, so there is no borderless mode or saved game window position to set. |
| Performance: Enable FPS Limit | On/off, default off | no | Pyreal has no frame limit or background-drawing patch of RynthCore's kind; its graphics options are under Pyreal Options. |
| Performance: Focused FPS | Whole number 10 to 240, default 60 | no | Pyreal has no frame limit or background-drawing patch of RynthCore's kind; its graphics options are under Pyreal Options. |
| Performance: Background FPS | Whole number 5 to 60, default 30 | no | Pyreal has no frame limit or background-drawing patch of RynthCore's kind; its graphics options are under Pyreal Options. |
| Performance: Video patch | Choice of Off, World when unfocused, World (keep AC's UI), All (session only), default Off | no | Pyreal has no frame limit or background-drawing patch of RynthCore's kind; its graphics options are under Pyreal Options. |
| Performance: Frame cap while patched | Whole number 0 to 60, default 0 | no | Pyreal has no frame limit or background-drawing patch of RynthCore's kind; its graphics options are under Pyreal Options. |
| Performance: Background Identify | Choice of All, Limited, Off, default Limited | no | Pyreal has no frame limit or background-drawing patch of RynthCore's kind; its graphics options are under Pyreal Options. |
| Disconnects And Updates: Close Client on Server Disconnect | On/off, default on | no | Pyreal has no close-on-disconnect or held-reload behaviour (there is no RynthCore engine reload). |
| Disconnects And Updates: Hold reloads while in the world | On/off, default off | no | Pyreal has no close-on-disconnect or held-reload behaviour (there is no RynthCore engine reload). |
| Disconnects And Updates: Give up holding after (min) | Whole number 1 to 240, default 10 | no | Pyreal has no close-on-disconnect or held-reload behaviour (there is no RynthCore engine reload). |
| Server: Server | Server list | no | Pyreal picks its server on the connect screen; this list of servers and settings plugins is RynthCore's. |

## Hotkeys (0 of 2 ported)

| Row | RynthAi type and default | Ported | Pyreal setting, or what is missing |
| --- | --- | --- | --- |
| Insert Key Releases the UI | On/off, default off | no | Pyreal binds keys on its own Key Bindings page (Pyreal Options), a different list of actions; RynthAi's hotkey list and the Insert UI toggle have no equal. |
| Hotkeys | Hotkeys editor | no | Pyreal binds keys on its own Key Bindings page (Pyreal Options), a different list of actions; RynthAi's hotkey list and the Insert UI toggle have no equal. |

## General (2 of 22 ported)

| Row | RynthAi type and default | Ported | Pyreal setting, or what is missing |
| --- | --- | --- | --- |
| Starting Up: Start Macro On Login | On/off, default off | no | Pyreal has no setting to start the macro or a patrol at login, to resume a meta after a reload or to yield to VTank. |
| Starting Up: Patrol On Login | On/off, default off | no | Pyreal has no setting to start the macro or a patrol at login, to resume a meta after a reload or to yield to VTank. |
| Starting Up: Hunt On Login | On/off, default off | yes | Where to Hunt: on login. Where to Hunt's On Login: an area hunt with Auto-Combat starts at login. |
| Starting Up: Resume Meta After Reload | On/off, default on | no | Pyreal has no setting to start the macro or a patrol at login, to resume a meta after a reload or to yield to VTank. |
| Starting Up: Yield to VTank | On/off, default on | no | Pyreal has no setting to start the macro or a patrol at login, to resume a meta after a reload or to yield to VTank. |
| Between Fights: Peace Mode When Idle | On/off, default off | no | Pyreal's Auto-Combat has no peace mode when idle or put-weapons-back after heals. |
| Between Fights: Weapons Back After Heals | On/off, default off | no | Pyreal's Auto-Combat has no peace mode when idle or put-weapons-back after heals. |
| Safety Stops: Escape Acid and Lava | On/off, default on | no | Pyreal has no setting to escape acid and lava, leave the game on death, stop on missing components or a full pack, or warn about components. |
| Safety Stops: Stop Macro On Death | On/off, default off | yes | Staying Safe: after a death is Stop. Staying Safe's After a death: Stop. Off picks "Rebuff, go back and take the corpse back". |
| Safety Stops: Leave Game On Death | Choice of Off, Log out, Exit the game, default Off | no | Pyreal has no setting to escape acid and lava, leave the game on death, stop on missing components or a full pack, or warn about components. |
| Safety Stops: Stop Macro On No Components | On/off, default off | no | Pyreal has no setting to escape acid and lava, leave the game on death, stop on missing components or a full pack, or warn about components. |
| Safety Stops: Show No Components Warning | On/off, default on | no | Pyreal has no setting to escape acid and lava, leave the game on death, stop on missing components or a full pack, or warn about components. |
| Safety Stops: Recall When Low On Components | On/off, default off | no | Pyreal has no setting to escape acid and lava, leave the game on death, stop on missing components or a full pack, or warn about components. |
| Safety Stops: Low Tapers At | Whole number 0 to 500, default 10 | no | Pyreal has no setting to escape acid and lava, leave the game on death, stop on missing components or a full pack, or warn about components. |
| Safety Stops: Low Scarabs At | Whole number 0 to 50, default 2 | no | Pyreal has no setting to escape acid and lava, leave the game on death, stop on missing components or a full pack, or warn about components. |
| Safety Stops: Stop Macro When Pack Full | On/off, default off | no | Pyreal has no setting to escape acid and lava, leave the game on death, stop on missing components or a full pack, or warn about components. |
| On Death: Recall On Death | Choice of Off, Cast a recall spell, Use a recall item, default Off | no | The window can't set Keep Hunting's recall after a death yet (the engine keeps recall_after_death, recall_spell and recall_item). |
| On Death: Recall Spell | Choice of Primary Portal Recall (48), default Primary Portal Recall (48) | no | The window can't set Keep Hunting's recall after a death yet (the engine keeps recall_after_death, recall_spell and recall_item). |
| On Death: Recall Item | Text, default empty | no | The window can't set Keep Hunting's recall after a death yet (the engine keeps recall_after_death, recall_spell and recall_item). |
| Fellowship: Auto Fellowship Management | On/off, default off | no | Pyreal has no automatic fellowship management. |
| Fellowship: Open fellowship on create | On/off, default on | no | Pyreal has no automatic fellowship management. |
| Server Features: Vaulted Dungeons | On/off, default off | no | Pyreal has no vaulted dungeon feature. |

## Recharge (10 of 16 ported)

| Row | RynthAi type and default | Ported | Pyreal setting, or what is missing |
| --- | --- | --- | --- |
| In Combat — target within Monster Range (%): Heal At | Whole number 0 to 100, default 60 | yes | the dashboard's heal-at |
| In Combat — target within Monster Range (%): Re-stam At | Whole number 0 to 100, default 30 | yes | the dashboard's restam-at |
| In Combat — target within Monster Range (%): Re-stam To | Whole number 0 to 100, default 0 | yes | the dashboard's restam-to |
| In Combat — target within Monster Range (%): Get Mana At | Whole number 0 to 100, default 40 | yes | the dashboard's get-mana-at |
| Idle Top-Off — no targets in range (%): Top HP | Whole number 0 to 100, default 95 | yes | the dashboard's top-hp |
| Idle Top-Off — no targets in range (%): Top Stam | Whole number 0 to 100, default 95 | yes | the dashboard's top-stam |
| Idle Top-Off — no targets in range (%): Top Mana | Whole number 0 to 100, default 95 | yes | the dashboard's top-mana |
| Kits & Potions: Use Potions | On/off, default on | no | The window can't set potion use, field rations, kit modes or kit success yet (the engine keeps min_chance for kits). |
| Kits & Potions: Make Field Rations Below | Whole number 0 to 100, default 5 | no | The window can't set potion use, field rations, kit modes or kit success yet (the engine keeps min_chance for kits). |
| Kits & Potions: Use Kits In Magic Mode | On/off, default on | no | The window can't set potion use, field rations, kit modes or kit success yet (the engine keeps min_chance for kits). |
| Kits & Potions: Peace Mode For Kits | On/off, default off | no | The window can't set potion use, field rations, kit modes or kit success yet (the engine keeps min_chance for kits). |
| Kits & Potions: Emergency Heal At | Whole number 0 to 100, default 30 | yes | the dashboard's emergency-heal-at |
| Kits & Potions: Stamina To Health At | Whole number 0 to 100, default 30 | yes | the dashboard's stamina-to-health-at |
| Kits & Potions: Stamina To Health Min Stamina | Whole number 0 to 100, default 20 | yes | the dashboard's stamina-to-health-min-stamina |
| Kits & Potions: Kit Min Success % | Whole number 0 to 100, default 70 | no | The window can't set potion use, field rations, kit modes or kit success yet (the engine keeps min_chance for kits). |
| Kits & Potions: Stamina Kit Min Success % | Whole number 0 to 100, default 70 | no | The window can't set potion use, field rations, kit modes or kit success yet (the engine keeps min_chance for kits). |

## Combat (0 of 49 ported)

| Row | RynthAi type and default | Ported | Pyreal setting, or what is missing |
| --- | --- | --- | --- |
| Attack Power & Height: Use Recklessness | On/off, default off | no | The window can't set power, height or the Dirty Fighting rotation yet (the engine keeps power, height, missile_power, missile_height and dirty_fighting). |
| Attack Power & Height: Melee Auto Power | On/off, default on | no | The window can't set power, height or the Dirty Fighting rotation yet (the engine keeps power, height, missile_power, missile_height and dirty_fighting). |
| Attack Power & Height: Melee Power % | Whole number 0 to 100, default -1 | no | The window can't set power, height or the Dirty Fighting rotation yet (the engine keeps power, height, missile_power, missile_height and dirty_fighting). |
| Attack Power & Height: Melee Attack Height | Choice of Low, Medium, High, default Medium | no | The window can't set power, height or the Dirty Fighting rotation yet (the engine keeps power, height, missile_power, missile_height and dirty_fighting). |
| Attack Power & Height: Missile Auto Power | On/off, default on | no | The window can't set power, height or the Dirty Fighting rotation yet (the engine keeps power, height, missile_power, missile_height and dirty_fighting). |
| Attack Power & Height: Missile Power % | Whole number 0 to 100, default -1 | no | The window can't set power, height or the Dirty Fighting rotation yet (the engine keeps power, height, missile_power, missile_height and dirty_fighting). |
| Attack Power & Height: Missile Attack Height | Choice of Low, Medium, High, default Medium | no | The window can't set power, height or the Dirty Fighting rotation yet (the engine keeps power, height, missile_power, missile_height and dirty_fighting). |
| Attack Power & Height: Dirty Fighting rotation | On/off, default off | no | The window can't set power, height or the Dirty Fighting rotation yet (the engine keeps power, height, missile_power, missile_height and dirty_fighting). |
| Attack Power & Height: Effect order | Choice of 15 choices, default High, Medium, Low | no | The window can't set power, height or the Dirty Fighting rotation yet (the engine keeps power, height, missile_power, missile_height and dirty_fighting). |
| Attack Power & Height: Then attack | Choice of Attack Height setting, Low, Medium, High, default Attack Height setting | no | The window can't set power, height or the Dirty Fighting rotation yet (the engine keeps power, height, missile_power, missile_height and dirty_fighting). |
| Variable Power (monster rules): Variable Min % | Whole number 0 to 100, default 50 | no | The window can't set the variable power range yet (the engine keeps variable_power_min and variable_power_max). |
| Variable Power (monster rules): Variable Max % | Whole number 0 to 100, default 100 | no | The window can't set the variable power range yet (the engine keeps variable_power_min and variable_power_max). |
| Targeting: Targeting | Choice of Lowest health, Closest, Farthest, Least turning, default Lowest health | no | The window can't set targeting yet (the engine keeps ranking, target_lock, selected_first and give_up_seconds); Pyreal has no melee-through-walls, debuff-all or blacklist settings. |
| Targeting: Target Lock | On/off, default on | no | The window can't set targeting yet (the engine keeps ranking, target_lock, selected_first and give_up_seconds); Pyreal has no melee-through-walls, debuff-all or blacklist settings. |
| Targeting: Fight the monster I select | On/off, default off | no | The window can't set targeting yet (the engine keeps ranking, target_lock, selected_first and give_up_seconds); Pyreal has no melee-through-walls, debuff-all or blacklist settings. |
| Targeting: Melee through walls | On/off, default on | no | The window can't set targeting yet (the engine keeps ranking, target_lock, selected_first and give_up_seconds); Pyreal has no melee-through-walls, debuff-all or blacklist settings. |
| Targeting: Debuff every monster in range before attacking | On/off, default off | no | The window can't set targeting yet (the engine keeps ranking, target_lock, selected_first and give_up_seconds); Pyreal has no melee-through-walls, debuff-all or blacklist settings. |
| Targeting: Attempts Before Blacklist | Whole number 1 to 20, default 3 | no | The window can't set targeting yet (the engine keeps ranking, target_lock, selected_first and give_up_seconds); Pyreal has no melee-through-walls, debuff-all or blacklist settings. |
| Targeting: Blacklist Timeout (sec) | Whole number 5 to 120, default 30 | no | The window can't set targeting yet (the engine keeps ranking, target_lock, selected_first and give_up_seconds); Pyreal has no melee-through-walls, debuff-all or blacklist settings. |
| Targeting: No Progress Timeout (sec) | Whole number 0 to 300, default 0 | no | The window can't set targeting yet (the engine keeps ranking, target_lock, selected_first and give_up_seconds); Pyreal has no melee-through-walls, debuff-all or blacklist settings. |
| Targeting: Cast Settle (ms) | Whole number 500 to 5000, default 1500 | no | The window can't set targeting yet (the engine keeps ranking, target_lock, selected_first and give_up_seconds); Pyreal has no melee-through-walls, debuff-all or blacklist settings. |
| Weapon Swaps: Weakness Swap Min Gain % | Whole number 0 to 200, default 20 | no | Pyreal has no weakness swap gain, swap settle time or dual-wield preference; it keeps a weapon under a target health percent, which the window can't set yet. |
| Weapon Swaps: No Swap Under Target Health % | Whole number 0 to 100, default 25 | no | Pyreal has no weakness swap gain, swap settle time or dual-wield preference; it keeps a weapon under a target health percent, which the window can't set yet. |
| Weapon Swaps: Wait After Target Switch (ms) | Whole number 0 to 3000, default 750 | no | Pyreal has no weakness swap gain, swap settle time or dual-wield preference; it keeps a weapon under a target health percent, which the window can't set yet. |
| Weapon Swaps: Prefer Dual Wield | On/off, default off | no | Pyreal has no weakness swap gain, swap settle time or dual-wield preference; it keeps a weapon under a target health percent, which the window can't set yet. |
| Weapon Swaps: Off-hand Default | Choice of Auto, Shield, Weapon, None, default Auto | no | Pyreal has no weakness swap gain, swap settle time or dual-wield preference; it keeps a weapon under a target health percent, which the window can't set yet. |
| Line Of Sight: Enable Raycasting | On/off, default on | no | Pyreal has no raycasting line of sight or missile arc settings to bind. |
| Line Of Sight: Show Line of Sight | On/off, default off | no | Pyreal has no raycasting line of sight or missile arc settings to bind. |
| Line Of Sight: Use Arcs for Missile LoS | On/off, default off | no | Pyreal has no raycasting line of sight or missile arc settings to bind. |
| Line Of Sight: Bow | Number 10 to 60, default 25 | no | Pyreal has no raycasting line of sight or missile arc settings to bind. |
| Line Of Sight: Crossbow | Number 10 to 80, default 40 | no | Pyreal has no raycasting line of sight or missile arc settings to bind. |
| Line Of Sight: Atlatl | Number 10 to 60, default 22 | no | Pyreal has no raycasting line of sight or missile arc settings to bind. |
| Line Of Sight: Magic Arc | Number 10 to 60, default 40 | no | Pyreal has no raycasting line of sight or missile arc settings to bind. |
| Line Of Sight: Arc Clearance (m) | Number 0 to 3, default 0.5 | no | Pyreal has no raycasting line of sight or missile arc settings to bind. |
| Line Of Sight: LoS Debug Log | On/off, default off | no | Pyreal has no raycasting line of sight or missile arc settings to bind. |
| Hitting the Environment: Missile Response | Choice of Off, Move closer, New target, Move closer, then new target, default Off | no | Pyreal has no response to missiles or spells hitting the environment. |
| Hitting the Environment: Magic Response | Choice of Off, Move closer, New target, Move closer, then new target, default Off | no | Pyreal has no response to missiles or spells hitting the environment. |
| Hitting the Environment: Hits to trip | Whole number 1 to 10, default 2 | no | Pyreal has no response to missiles or spells hitting the environment. |
| Hitting the Environment: Window (s) | Whole number 5 to 120, default 20 | no | Pyreal has no response to missiles or spells hitting the environment. |
| Hitting the Environment: Move closer by (m) | Whole number 1 to 30, default 6 | no | Pyreal has no response to missiles or spells hitting the environment. |
| Hitting the Environment: Closest (m) | Whole number 1 to 30, default 3 | no | Pyreal has no response to missiles or spells hitting the environment. |
| Hitting the Environment: Skip target (s) | Whole number 5 to 300, default 30 | no | Pyreal has no response to missiles or spells hitting the environment. |
| Missile Ammo Crafting: Enable Missile Crafting | On/off, default on | no | Pyreal does not craft missile ammunition. |
| Pull Away (Kite): Pull Distance (m) | Whole number 3 to 100, default 20 | no | Pyreal has these on the Monsters window's DEFAULT page; the window can't set them yet. |
| Pull Away (Kite): Tag Before Fleeing | On/off, default on | no | Pyreal has these on the Monsters window's DEFAULT page; the window can't set them yet. |
| Native Attack And Pets: Use Native Attack | On/off, default on | no | Pyreal has no switch for the game's own attack. |
| Native Attack And Pets: Summon Pets | On/off, default off | no | Pyreal has these on the Monsters window's DEFAULT page; the window can't set them yet. |
| Native Attack And Pets: Pet Min Monsters | Whole number 1 to 20, default 1 | no | Pyreal has these on the Monsters window's DEFAULT page; the window can't set them yet. |
| Native Attack And Pets: Pet Range | Whole number 1 to 50, default 5 | no | Pyreal has these on the Monsters window's DEFAULT page; the window can't set them yet. |

## Spell Combat (2 of 24 ported)

| Row | RynthAi type and default | Ported | Pyreal setting, or what is missing |
| --- | --- | --- | --- |
| Attack Spell Shapes (Default monster): Use streaks instead of bolts | On/off, default off | no | Pyreal chooses a spell's shape by its monster rules and weakness; it has no default shape switches to bind. |
| Attack Spell Shapes (Default monster): Use arcs instead of bolts | On/off, default off | no | Pyreal chooses a spell's shape by its monster rules and weakness; it has no default shape switches to bind. |
| Attack Spell Shapes (Default monster): Use blasts instead of bolts | On/off, default off | no | Pyreal chooses a spell's shape by its monster rules and weakness; it has no default shape switches to bind. |
| Attack Spell Shapes (Default monster): Use bolts | On/off, default on | no | Pyreal chooses a spell's shape by its monster rules and weakness; it has no default shape switches to bind. |
| Attack Spell Shapes (Default monster): Use rings when monsters crowd | On/off, default off | no | Pyreal chooses a spell's shape by its monster rules and weakness; it has no default shape switches to bind. |
| Attack Spell Shapes (Default monster): Use walls when monsters line up | On/off, default off | no | Pyreal chooses a spell's shape by its monster rules and weakness; it has no default shape switches to bind. |
| Attack Spell Shapes (Default monster): Per monster | Button "Open Monsters" | yes | opens the Monsters window. Opens Pyreal's Monsters window. |
| Casting: Attack Spell Delay (ms) | Whole number 0 to 5000, default 1500 | no | Pyreal has no attack spell delay, dispel self, dispel items or mana charge options. |
| Casting: Cast Dispel Self | On/off, default off | no | Pyreal has no attack spell delay, dispel self, dispel items or mana charge options. |
| Casting: Use Dispel Items | On/off, default off | no | Pyreal has no attack spell delay, dispel self, dispel items or mana charge options. |
| Casting: M. Charges When Off | On/off, default off | no | Pyreal has no attack spell delay, dispel self, dispel items or mana charge options. |
| Ring Spell Override: Min Ring Targets | Whole number 1 to 20, default 4 | no | The window can't set the ring, blast or wall target counts and the wall range yet (the engine keeps ring_targets, blast_targets, wall_range and wall_targets). |
| Blast Spell Override: Blast Range (yd) | Whole number 0 to 100, default 0 | yes | the dashboard's blast. RynthAi's combat "yards" are the game's metres, as Pyreal's are. |
| Blast Spell Override: Min Blast Targets | Whole number 1 to 20, default 3 | no | The window can't set the ring, blast or wall target counts and the wall range yet (the engine keeps ring_targets, blast_targets, wall_range and wall_targets). |
| Wall Spell Override: Wall Range (yd) | Whole number 0 to 100, default 0 | no | The window can't set the ring, blast or wall target counts and the wall range yet (the engine keeps ring_targets, blast_targets, wall_range and wall_targets). |
| Wall Spell Override: Min Wall Targets | Whole number 1 to 20, default 3 | no | The window can't set the ring, blast or wall target counts and the wall range yet (the engine keeps ring_targets, blast_targets, wall_range and wall_targets). |
| Spell Difficulty (Min Buffed Skill): Level 1 | Whole number 1 to 500, default 35 | no | Pyreal picks spell levels by its own rules; it has no minimum buffed skill per level to set. |
| Spell Difficulty (Min Buffed Skill): Level 2 | Whole number 1 to 500, default 85 | no | Pyreal picks spell levels by its own rules; it has no minimum buffed skill per level to set. |
| Spell Difficulty (Min Buffed Skill): Level 3 | Whole number 1 to 500, default 135 | no | Pyreal picks spell levels by its own rules; it has no minimum buffed skill per level to set. |
| Spell Difficulty (Min Buffed Skill): Level 4 | Whole number 1 to 500, default 185 | no | Pyreal picks spell levels by its own rules; it has no minimum buffed skill per level to set. |
| Spell Difficulty (Min Buffed Skill): Level 5 | Whole number 1 to 500, default 235 | no | Pyreal picks spell levels by its own rules; it has no minimum buffed skill per level to set. |
| Spell Difficulty (Min Buffed Skill): Level 6 | Whole number 1 to 500, default 285 | no | Pyreal picks spell levels by its own rules; it has no minimum buffed skill per level to set. |
| Spell Difficulty (Min Buffed Skill): Level 7 | Whole number 1 to 500, default 335 | no | Pyreal picks spell levels by its own rules; it has no minimum buffed skill per level to set. |
| Spell Difficulty (Min Buffed Skill): Level 8 | Whole number 1 to 500, default 435 | no | Pyreal picks spell levels by its own rules; it has no minimum buffed skill per level to set. |

## Ranges (3 of 6 ported)

| Row | RynthAi type and default | Ported | Pyreal setting, or what is missing |
| --- | --- | --- | --- |
| Standard Ranges (Yards): Monster Range | Whole number 1 to 200, default 50 | yes | the dashboard's monster-range. RynthAi's combat "yards" are the game's metres, as Pyreal's are. |
| Standard Ranges (Yards): Ring Range | Whole number 1 to 50, default 5 | yes | the dashboard's ring-range. RynthAi's combat "yards" are the game's metres, as Pyreal's are. |
| Standard Ranges (Yards): Approach Range | Whole number 1 to 50, default 4 | no | Pyreal has no approach range (RynthAi's own engine leaves it unread). |
| Standard Ranges (Yards): Disengage Range | Whole number 0 to 200, default 0 | no | The window can't set the disengage range yet (the engine keeps it as disengage). |
| Corpse Acquisition (Yards): Corpse Max (yd) | Number 0.5 to 50, default 10 | yes | the dashboard's corpse-range. Pyreal keeps whole metres: a yard here is 0.9144 of one. |
| Corpse Acquisition (Yards): Corpse Min (yd) | Number 0.5 to 20, default 2 | no | Pyreal has a corpse range (the maximum) but no minimum. |

## Navigation (4 of 43 ported)

| Row | RynthAi type and default | Ported | Pyreal setting, or what is missing |
| --- | --- | --- | --- |
| Boost Nav Priority | On/off, default off | no | Pyreal has no priority boost for navigation. |
| Nav point reach (yd) | Number 0.5 to 20, default 1.5 | yes | the dashboard's nav-reach. A tenth of a metre at the least, as the dashboard sets it. |
| Nav Marker Display: Breadcrumbs | On/off, default on | no | Pyreal's Options has Navigation Markers (on or off and how far); breadcrumbs, thickness, height, slope, passability, labels and the guide line have no setting. |
| Nav Marker Display: Route Overlay | On/off, default on | no | Pyreal's Options has Navigation Markers (on or off and how far); breadcrumbs, thickness, height, slope, passability, labels and the guide line have no setting. |
| Nav Marker Display: Ring Thickness | Number 1 to 16, default 6 | no | Pyreal's Options has Navigation Markers (on or off and how far); breadcrumbs, thickness, height, slope, passability, labels and the guide line have no setting. |
| Nav Marker Display: Line Thickness | Number 1 to 16, default 6 | no | Pyreal's Options has Navigation Markers (on or off and how far); breadcrumbs, thickness, height, slope, passability, labels and the guide line have no setting. |
| Nav Marker Display: Height Offset | Number -5 to 5, default 0.05 | no | Pyreal's Options has Navigation Markers (on or off and how far); breadcrumbs, thickness, height, slope, passability, labels and the guide line have no setting. |
| Nav Marker Display: Slope Sink | Number 0 to 8, default 1.5 | no | Pyreal's Options has Navigation Markers (on or off and how far); breadcrumbs, thickness, height, slope, passability, labels and the guide line have no setting. |
| Nav Marker Display: Show Terrain Passability | On/off, default on | no | Pyreal's Options has Navigation Markers (on or off and how far); breadcrumbs, thickness, height, slope, passability, labels and the guide line have no setting. |
| Nav Marker Display: Waypoint Labels | Choice of Off, Numbers, Numbers and names, default Numbers | no | Pyreal's Options has Navigation Markers (on or off and how far); breadcrumbs, thickness, height, slope, passability, labels and the guide line have no setting. |
| Nav Marker Display: Guide Line | On/off, default off | no | Pyreal's Options has Navigation Markers (on or off and how far); breadcrumbs, thickness, height, slope, passability, labels and the guide line have no setting. |
| Navmesh View: Show Navmesh | On/off, default off | no | Pyreal has no navmesh and no RynthNav to draw one. |
| Navmesh View: Green Floor | On/off, default off | no | Pyreal has no navmesh and no RynthNav to draw one. |
| Navmesh View: Red Walls | On/off, default off | no | Pyreal has no navmesh and no RynthNav to draw one. |
| Navmesh View: Mesh Radius (m) | Whole number 10 to 150, default 60 | no | Pyreal has no navmesh and no RynthNav to draw one. |
| Navmesh View: Mesh Detail (triangles) | Whole number 200 to 7000, default 3000 | no | Pyreal has no navmesh and no RynthNav to draw one. |
| Doors: Open Doors While Navigating | On/off, default off | no | Pyreal has no door opening or unlocking while it navigates. |
| Doors: Door Detection Range (yd) | Number 0.1 to 70, default 5 | no | Pyreal has no door opening or unlocking while it navigates. |
| Doors: Only Doors On My Path | On/off, default off | no | Pyreal has no door opening or unlocking while it navigates. |
| Doors: Auto-Unlock Doors | On/off, default off | no | Pyreal has no door opening or unlocking while it navigates. |
| Getting Back On Route: Go To Closest Waypoint | On/off, default on | no | Pyreal has no setting for where to rejoin a route. |
| Dungeon Patrol: Coverage | Choice of Whole dungeon, Loops only, Everything, Sweep (by sight), default Whole dungeon | no | Pyreal's dungeon patrol is not in the window yet: its Roam an Area visits a dungeon's rooms by its own rules, with no coverage, sight, dead end or wall settings. |
| Dungeon Patrol: Sight Distance (yd) | Number 5 to 60, default 20 | no | Pyreal's dungeon patrol is not in the window yet: its Roam an Area visits a dungeon's rooms by its own rules, with no coverage, sight, dead end or wall settings. |
| Dungeon Patrol: Skip Dead Ends Up To (cells) | Whole number 0 to 30, default 10 | no | Pyreal's dungeon patrol is not in the window yet: its Roam an Area visits a dungeon's rooms by its own rules, with no coverage, sight, dead end or wall settings. |
| Dungeon Patrol: Avoid Lava/Acid Floors | On/off, default on | no | Pyreal's dungeon patrol is not in the window yet: its Roam an Area visits a dungeon's rooms by its own rules, with no coverage, sight, dead end or wall settings. |
| Dungeon Patrol: Distance From Walls (yd) | Number 0.5 to 2, default 1 | no | Pyreal's dungeon patrol is not in the window yet: its Roam an Area visits a dungeon's rooms by its own rules, with no coverage, sight, dead end or wall settings. |
| Dungeon Patrol: Walk Into Rooms From (yd) | Number 3 to 40, default 10 | no | Pyreal's dungeon patrol is not in the window yet: its Roam an Area visits a dungeon's rooms by its own rules, with no coverage, sight, dead end or wall settings. |
| Outdoor Hunt: Hunt Range (yd) | Number 10 to 2000, default 60 | yes | Where to Hunt: range. Where to Hunt's range, whole metres (RynthAi's yards are the game's metres). |
| Outdoor Hunt: Hunt Radius (yd) | Number 0 to 2000, default 0 | yes | Where to Hunt: radius. Where to Hunt's radius, whole metres; 0 is anywhere. |
| Outdoor Hunt: Go for | Choice of Nearest monster, Biggest pack, Most XP, default Nearest monster | yes | Where to Hunt: go for |
| Steering: Stop & Turn Angle | Number 1 to 90, default 20 | no | Pyreal steers by its own movement code, with no turn angles, dead zone, lookahead or turn rate to set. |
| Steering: Resume Run Angle | Number 1 to 45, default 10 | no | Pyreal steers by its own movement code, with no turn angles, dead zone, lookahead or turn rate to set. |
| Steering: Dead Zone | Number 0.5 to 20, default 4 | no | Pyreal steers by its own movement code, with no turn angles, dead zone, lookahead or turn rate to set. |
| Steering: Sweep Detect Mult | Number 0.5 to 10, default 2.5 | no | Pyreal steers by its own movement code, with no turn angles, dead zone, lookahead or turn rate to set. |
| Steering: Lookahead (yd) | Number 0 to 30, default 4 | no | Pyreal steers by its own movement code, with no turn angles, dead zone, lookahead or turn rate to set. |
| Steering: Turn Rate (deg/s) | Number 30 to 720, default 270 | no | Pyreal steers by its own movement code, with no turn angles, dead zone, lookahead or turn rate to set. |
| Steering: Post-Portal Delay (s) | Number 0 to 30, default 4 | no | Pyreal steers by its own movement code, with no turn angles, dead zone, lookahead or turn rate to set. |
| Tier 2 Tuning: Speed | Number 0.1 to 5, default 1 | no | Pyreal has no second movement tier (RynthAi's engine leaves these unread). |
| Tier 2 Tuning: Walk Within (yd) | Number 1 to 50, default 5 | no | Pyreal has no second movement tier (RynthAi's engine leaves these unread). |
| Tier 2 Tuning: Stop Distance (yd) | Number 0.1 to 10, default 0.5 | no | Pyreal has no second movement tier (RynthAi's engine leaves these unread). |
| Tier 2 Tuning: Reissue Timeout (ms) | Number 100 to 10000, default 2000 | no | Pyreal has no second movement tier (RynthAi's engine leaves these unread). |
| Tier 2 Tuning: Max Range (yd) | Number 50 to 2000, default 500 | no | Pyreal has no second movement tier (RynthAi's engine leaves these unread). |
| Tier 2 Tuning: Max Landblock Dist | Whole number 1 to 20, default 3 | no | Pyreal has no second movement tier (RynthAi's engine leaves these unread). |

## Buffing (1 of 37 ported)

| Row | RynthAi type and default | Ported | Pyreal setting, or what is missing |
| --- | --- | --- | --- |
| Enable Buffing | On/off, default on | yes | the Auto-Buff switch. Auto-Buff's switch. |
| Buff Profiles | Button "Spells..." | no | Pyreal picks a buff profile under Loaded files (the RynthAi panel); there is no Spells window button to open it. |
| Rebuff When Idle | On/off, default off | no | The window can't set Auto-Buff's timing and options yet (the engine keeps rebuff_minutes, refresh_minutes, cast_over_item_buffs and idle_minutes); Pyreal has no spell interval or buff item switch. |
| Rebuff With (seconds left) | Whole number 30 to 1800, default 300 | no | The window can't set Auto-Buff's timing and options yet (the engine keeps rebuff_minutes, refresh_minutes, cast_over_item_buffs and idle_minutes); Pyreal has no spell interval or buff item switch. |
| Also Refresh Under (seconds left) | Whole number 30 to 3600, default 1200 | no | The window can't set Auto-Buff's timing and options yet (the engine keeps rebuff_minutes, refresh_minutes, cast_over_item_buffs and idle_minutes); Pyreal has no spell interval or buff item switch. |
| Idle Margin (minutes) | Whole number 0 to 60, default 2 | no | The window can't set Auto-Buff's timing and options yet (the engine keeps rebuff_minutes, refresh_minutes, cast_over_item_buffs and idle_minutes); Pyreal has no spell interval or buff item switch. |
| Cast buffs even when an item gives them | On/off, default on | no | The window can't set Auto-Buff's timing and options yet (the engine keeps rebuff_minutes, refresh_minutes, cast_over_item_buffs and idle_minutes); Pyreal has no spell interval or buff item switch. |
| Recast dispelled buffs in a fight | On/off, default on | no | The window can't set Auto-Buff's timing and options yet (the engine keeps rebuff_minutes, refresh_minutes, cast_over_item_buffs and idle_minutes); Pyreal has no spell interval or buff item switch. |
| Skip buffs this character can't use | On/off, default on | no | The window can't set Auto-Buff's timing and options yet (the engine keeps rebuff_minutes, refresh_minutes, cast_over_item_buffs and idle_minutes); Pyreal has no spell interval or buff item switch. |
| Use fellowship buffs in a fellowship | On/off, default off | no | The window can't set Auto-Buff's timing and options yet (the engine keeps rebuff_minutes, refresh_minutes, cast_over_item_buffs and idle_minutes); Pyreal has no spell interval or buff item switch. |
| Buffs Left Out | Button "List in chat" | no | Pyreal has no list of the buffs the character can't use. |
| Buff Spell Interval (ms) | Whole number 100 to 1500, default 400 | no | The window can't set Auto-Buff's timing and options yet (the engine keeps rebuff_minutes, refresh_minutes, cast_over_item_buffs and idle_minutes); Pyreal has no spell interval or buff item switch. |
| Use Buff Items | On/off, default on | no | The window can't set Auto-Buff's timing and options yet (the engine keeps rebuff_minutes, refresh_minutes, cast_over_item_buffs and idle_minutes); Pyreal has no spell interval or buff item switch. |
| Protections (untick to skip): Armor | On/off, default on | no | Pyreal skips buffs by its buff profile. It has no tick for each protection. |
| Protections (untick to skip): Fire Protection | On/off, default on | no | Pyreal skips buffs by its buff profile. It has no tick for each protection. |
| Protections (untick to skip): Cold Protection | On/off, default on | no | Pyreal skips buffs by its buff profile. It has no tick for each protection. |
| Protections (untick to skip): Acid Protection | On/off, default on | no | Pyreal skips buffs by its buff profile. It has no tick for each protection. |
| Protections (untick to skip): Lightning Protection | On/off, default on | no | Pyreal skips buffs by its buff profile. It has no tick for each protection. |
| Protections (untick to skip): Blade Protection | On/off, default on | no | Pyreal skips buffs by its buff profile. It has no tick for each protection. |
| Protections (untick to skip): Piercing Protection | On/off, default on | no | Pyreal skips buffs by its buff profile. It has no tick for each protection. |
| Protections (untick to skip): Bludgeoning Protection | On/off, default on | no | Pyreal skips buffs by its buff profile. It has no tick for each protection. |
| Banes (untick to skip): Impenetrability | On/off, default on | no | Pyreal skips buffs by its buff profile. It has no tick for each bane. |
| Banes (untick to skip): Flame Bane | On/off, default on | no | Pyreal skips buffs by its buff profile. It has no tick for each bane. |
| Banes (untick to skip): Frost Bane | On/off, default on | no | Pyreal skips buffs by its buff profile. It has no tick for each bane. |
| Banes (untick to skip): Acid Bane | On/off, default on | no | Pyreal skips buffs by its buff profile. It has no tick for each bane. |
| Banes (untick to skip): Lightning Bane | On/off, default on | no | Pyreal skips buffs by its buff profile. It has no tick for each bane. |
| Banes (untick to skip): Blade Bane | On/off, default on | no | Pyreal skips buffs by its buff profile. It has no tick for each bane. |
| Banes (untick to skip): Piercing Bane | On/off, default on | no | Pyreal skips buffs by its buff profile. It has no tick for each bane. |
| Banes (untick to skip): Bludgeoning Bane | On/off, default on | no | Pyreal skips buffs by its buff profile. It has no tick for each bane. |
| Buff Difficulty (Min Buffed Skill): Level 1 | Whole number 1 to 500, default 35 | no | Pyreal picks buff levels by its own rules; it has no minimum buffed skill per level to set. |
| Buff Difficulty (Min Buffed Skill): Level 2 | Whole number 1 to 500, default 85 | no | Pyreal picks buff levels by its own rules; it has no minimum buffed skill per level to set. |
| Buff Difficulty (Min Buffed Skill): Level 3 | Whole number 1 to 500, default 135 | no | Pyreal picks buff levels by its own rules; it has no minimum buffed skill per level to set. |
| Buff Difficulty (Min Buffed Skill): Level 4 | Whole number 1 to 500, default 185 | no | Pyreal picks buff levels by its own rules; it has no minimum buffed skill per level to set. |
| Buff Difficulty (Min Buffed Skill): Level 5 | Whole number 1 to 500, default 235 | no | Pyreal picks buff levels by its own rules; it has no minimum buffed skill per level to set. |
| Buff Difficulty (Min Buffed Skill): Level 6 | Whole number 1 to 500, default 285 | no | Pyreal picks buff levels by its own rules; it has no minimum buffed skill per level to set. |
| Buff Difficulty (Min Buffed Skill): Level 7 | Whole number 1 to 500, default 335 | no | Pyreal picks buff levels by its own rules; it has no minimum buffed skill per level to set. |
| Buff Difficulty (Min Buffed Skill): Level 8 | Whole number 1 to 500, default 435 | no | Pyreal picks buff levels by its own rules; it has no minimum buffed skill per level to set. |

## Looting (4 of 31 ported)

| Row | RynthAi type and default | Ported | Pyreal setting, or what is missing |
| --- | --- | --- | --- |
| Loot Profile | Choice of (the loot profiles), default (the loot profiles) | yes | Auto-Loot: profile. The first choice is Pyreal's Keep marks only, with no profile. |
| Enable Looting | On/off, default off | yes | the Auto-Loot switch. Auto-Loot's switch. |
| Boost Loot Priority | On/off, default off | no | Pyreal has no loot mode, rare-only corpses, chest handling with the macro off, relock wait, jump or ground looting settings, and no loot priority boost. |
| Loot Mode | Choice of Profile, Rares and needed mana stones only, default Profile | no | Pyreal has no loot mode, rare-only corpses, chest handling with the macro off, relock wait, jump or ground looting settings, and no loot priority boost. |
| Loot Only Rare Corpses | On/off, default off | no | Pyreal has no loot mode, rare-only corpses, chest handling with the macro off, relock wait, jump or ground looting settings, and no loot priority boost. |
| Learn Unknown Spells | On/off, default on | no | Pyreal has no loot mode, rare-only corpses, chest handling with the macro off, relock wait, jump or ground looting settings, and no loot priority boost. |
| Pickup with macro off | On/off, default on | no | Pyreal has no loot mode, rare-only corpses, chest handling with the macro off, relock wait, jump or ground looting settings, and no loot priority boost. |
| Leave the chest open | On/off, default off | no | Pyreal has no loot mode, rare-only corpses, chest handling with the macro off, relock wait, jump or ground looting settings, and no loot priority boost. |
| Loot Nearby Chests | On/off, default off | yes | Auto-Loot: chests. Auto-Loot's Open and loot chests too. |
| Chest relock wait (s) | Whole number 5 to 600, default 125 | no | Pyreal has no loot mode, rare-only corpses, chest handling with the macro off, relock wait, jump or ground looting settings, and no loot priority boost. |
| Stop Looting When Pack Full | On/off, default on | no | Pyreal has no loot mode, rare-only corpses, chest handling with the macro off, relock wait, jump or ground looting settings, and no loot priority boost. |
| Jump When Looting | On/off, default off | no | Pyreal has no loot mode, rare-only corpses, chest handling with the macro off, relock wait, jump or ground looting settings, and no loot priority boost. |
| Jump Height | Whole number 1 to 100, default 10 | no | Pyreal has no loot mode, rare-only corpses, chest handling with the macro off, relock wait, jump or ground looting settings, and no loot priority boost. |
| Loot Items On Ground | On/off, default off | no | Pyreal has no loot mode, rare-only corpses, chest handling with the macro off, relock wait, jump or ground looting settings, and no loot priority boost. |
| Loot By Name: Names | Text, default empty | no | Pyreal has no list of names to open or pick up. |
| Loot By Name: Radius (yd) | Number 3 to 200, default 30 | no | Pyreal has no list of names to open or pick up. |
| Corpse Ownership: Loot From | Choice of My Kills Only, Fellowship Kills, All Corpses, default My Kills Only | yes | Auto-Loot: fellows. My Kills Only and Fellowship Kills are Auto-Loot's Loot your fellows' kills too. Greyed choice All Corpses: Pyreal loots your own kills or your fellowship's. It has no choice to loot every corpse. |
| Corpse Ownership: Recover My Corpse | On/off, default on | no | Pyreal has no recover-corpse or travel-back settings or the corpse commands behind these buttons. |
| Corpse Ownership: Travel Back To My Corpse | On/off, default off | no | Pyreal has no recover-corpse or travel-back settings or the corpse commands behind these buttons. |
| Corpse Ownership: Where Is My Corpse | Button "Say in chat" | no | Pyreal has no recover-corpse or travel-back settings or the corpse commands behind these buttons. |
| Corpse Ownership: Go To My Corpse | Button "Go" | no | Pyreal has no recover-corpse or travel-back settings or the corpse commands behind these buttons. |
| Corpse Ownership: Stop Going To My Corpse | Button "Stop" | no | Pyreal has no recover-corpse or travel-back settings or the corpse commands behind these buttons. |
| Loot Timers (ms): Optimized defaults | Button "Use optimized defaults" | no | Pyreal paces its looting itself; it has no timers to set. |
| Loot Timers (ms): Inter-Item Delay | Whole number 0 to 5000, default 50 | no | Pyreal paces its looting itself; it has no timers to set. |
| Loot Timers (ms): Content Settle | Whole number 0 to 5000, default 100 | no | Pyreal paces its looting itself; it has no timers to set. |
| Loot Timers (ms): Empty Corpse Wait | Whole number 0 to 5000, default 300 | no | Pyreal paces its looting itself; it has no timers to set. |
| Loot Timers (ms): Closing Delay | Whole number 0 to 5000, default 200 | no | Pyreal paces its looting itself; it has no timers to set. |
| Loot Timers (ms): Assess Window | Whole number 0 to 5000, default 200 | no | Pyreal paces its looting itself; it has no timers to set. |
| Loot Timers (ms): Loot Retry Timeout | Whole number 0 to 10000, default 500 | no | Pyreal paces its looting itself; it has no timers to set. |
| Loot Timers (ms): Corpse Open Retry | Whole number 0 to 10000, default 1500 | no | Pyreal paces its looting itself; it has no timers to set. |
| Loot Timers (ms): Corpse Timeout | Whole number 0 to 60000, default 12000 | no | Pyreal paces its looting itself; it has no timers to set. |

## Inventory (1 of 20 ported)

| Row | RynthAi type and default | Ported | Pyreal setting, or what is missing |
| --- | --- | --- | --- |
| AC's Own Bags: AC's own bags | Button "Use AC's bags" | no | Pyreal has its own pack windows, with no retail bags to switch to. |
| Packs: Enable Autostack | On/off, default on | no | Pyreal's Tidy sorts the packs, but has no autostack or autocram switches or floating inventory HUDs. |
| Packs: Enable Autocram | On/off, default off | no | Pyreal's Tidy sorts the packs, but has no autostack or autocram switches or floating inventory HUDs. |
| Packs: Tidy Packs Now | Button "Stack and cram" | no | Pyreal's Tidy sorts the packs, but has no autostack or autocram switches or floating inventory HUDs. |
| Packs: Floating HUDs | Button "Inventory HUDs..." | no | Pyreal's Tidy sorts the packs, but has no autostack or autocram switches or floating inventory HUDs. |
| Aetheria: Unbox Aetheria When Idle | On/off, default off | no | Pyreal has no automatic Aetheria unboxing. |
| Aetheria: Unbox Aetheria Now | Button "Unbox" | no | Pyreal has no automatic Aetheria unboxing. |
| Salvage: Combine Salvage Bags | On/off, default on | yes | Auto-Loot: combine bags. Auto-Loot's Combine salvage bags of one material. |
| Salvage: Combine Bags During Salvage | On/off, default on | no | Pyreal has no setting to combine bags during salvage or to salvage without the panel. |
| Salvage: Salvage Without The Panel | On/off, default on | no | Pyreal has no setting to combine bags during salvage or to salvage without the panel. |
| Salvage Timers (ms) - First / Fast: Open (First) | Whole number 0 to 5000, default 400 | no | Pyreal paces its salvaging itself; it has no timers to set. |
| Salvage Timers (ms) - First / Fast: Open (Fast) | Whole number 0 to 2000, default 50 | no | Pyreal paces its salvaging itself; it has no timers to set. |
| Salvage Timers (ms) - First / Fast: Add Item (First) | Whole number 0 to 5000, default 600 | no | Pyreal paces its salvaging itself; it has no timers to set. |
| Salvage Timers (ms) - First / Fast: Add Item (Fast) | Whole number 0 to 2000, default 50 | no | Pyreal paces its salvaging itself; it has no timers to set. |
| Salvage Timers (ms) - First / Fast: Salvage Click | Whole number 0 to 2000, default 50 | no | Pyreal paces its salvaging itself; it has no timers to set. |
| Salvage Timers (ms) - First / Fast: Result (First) | Whole number 0 to 5000, default 1000 | no | Pyreal paces its salvaging itself; it has no timers to set. |
| Salvage Timers (ms) - First / Fast: Result (Fast) | Whole number 0 to 2000, default 250 | no | Pyreal paces its salvaging itself; it has no timers to set. |
| Giving And Trading: Give Interval (ms) | Whole number 50 to 2000, default 150 | no | Pyreal has no give queue interval to set. |
| Item Info: Describe Items When Selected | On/off, default on | no | Pyreal's assess-on-hover options are under Pyreal Options; this describe-on-select switch and its options have no setting. |
| Item Info: Item Info Options | Button "Open..." | no | Pyreal's assess-on-hover options are under Pyreal Options; this describe-on-select switch and its options have no setting. |

## Vendoring (0 of 9 ported)

| Row | RynthAi type and default | Ported | Pyreal setting, or what is missing |
| --- | --- | --- | --- |
| AutoVendor: Enabled | On/off, default off | no | Pyreal's Auto-Sell makes vendor trips by its own rules; it has no AutoVendor switch with test mode, buy and sell halves or merchant info. |
| AutoVendor: Test Mode (only print what it would do) | On/off, default on | no | Pyreal's Auto-Sell makes vendor trips by its own rules; it has no AutoVendor switch with test mode, buy and sell halves or merchant info. |
| AutoVendor: Buy | On/off, default on | no | Pyreal's Auto-Sell makes vendor trips by its own rules; it has no AutoVendor switch with test mode, buy and sell halves or merchant info. |
| AutoVendor: Sell | On/off, default on | no | Pyreal's Auto-Sell makes vendor trips by its own rules; it has no AutoVendor switch with test mode, buy and sell halves or merchant info. |
| AutoVendor: Only Sell From Main Pack | On/off, default off | no | Pyreal's Auto-Sell makes vendor trips by its own rules; it has no AutoVendor switch with test mode, buy and sell halves or merchant info. |
| AutoVendor: Show Merchant Info | On/off, default on | no | Pyreal's Auto-Sell makes vendor trips by its own rules; it has no AutoVendor switch with test mode, buy and sell halves or merchant info. |
| AutoVendor: Think When Finished | On/off, default off | no | Pyreal's Auto-Sell makes vendor trips by its own rules; it has no AutoVendor switch with test mode, buy and sell halves or merchant info. |
| /ub vendor open: Tries | Whole number 1 to 20, default 4 | no | Pyreal opens vendors itself, with no tries or wait to set. |
| /ub vendor open: Time Between Tries (ms) | Whole number 500 to 30000, default 5000 | no | Pyreal opens vendors itself, with no tries or wait to set. |

## Diagnostics (0 of 8 ported)

| Row | RynthAi type and default | Ported | Pyreal setting, or what is missing |
| --- | --- | --- | --- |
| Logging & Debugging: Debug to chat | On/off, default off | no | Pyreal logs through its own log files; it has no debug-to-chat switch, daily RynthAi log or log folder buttons. |
| Logging & Debugging: Daily RynthAi log file | On/off, default on | no | Pyreal logs through its own log files; it has no debug-to-chat switch, daily RynthAi log or log folder buttons. |
| Logging & Debugging: Log Folder | Button "Open" | no | Pyreal logs through its own log files; it has no debug-to-chat switch, daily RynthAi log or log folder buttons. |
| Logging & Debugging: Old Log Files | Button "Prune" | no | Pyreal logs through its own log files; it has no debug-to-chat switch, daily RynthAi log or log folder buttons. |
| Trace Per Category: Categories | Trace categories | no | Pyreal has no per-category trace levels. |
| UI Frame Cost: Time the UI frame's parts | On/off, default on | no | Pyreal's Client Monitor shows frame times; it has no slow-frame log with a threshold. |
| UI Frame Cost: Slow frame (ms) | Whole number 5 to 500, default 50 | no | Pyreal's Client Monitor shows frame times; it has no slow-frame log with a threshold. |
| UI Frame Cost: Breakdown | Button "Print to chat" | no | Pyreal's Client Monitor shows frame times; it has no slow-frame log with a threshold. |

## What to build next

Grouped by feature, the largest first. Each says what the rows need.

### Text size per panel (17 rows)

Pyreal has one Interface Scale for every window, set in Pyreal Options. It has no text size for each panel.

Rows: Interface: All Panels; Interface: Size Each Panel Separately; Interface: RynthAi Dashboard; Interface: Meta; Interface: Damage; Interface: Settings; Interface: Monsters; Interface: Nav; Interface: Items; Interface: Lua; Interface: Radar; Interface: Chat Filters; and 5 more.

### Buffs to skip (16 rows)

Pyreal skips buffs by its buff profile. It has no tick for each protection.

Rows: Buffing: Armor; Buffing: Fire Protection; Buffing: Cold Protection; Buffing: Acid Protection; Buffing: Lightning Protection; Buffing: Blade Protection; Buffing: Piercing Protection; Buffing: Bludgeoning Protection; Buffing: Impenetrability; Buffing: Flame Bane; Buffing: Frost Bane; Buffing: Acid Bane; and 4 more.

### Spell difficulty tiers (16 rows)

Pyreal picks spell levels by its own rules; it has no minimum buffed skill per level to set.

Rows: Spell Combat: Level 1; Spell Combat: Level 2; Spell Combat: Level 3; Spell Combat: Level 4; Spell Combat: Level 5; Spell Combat: Level 6; Spell Combat: Level 7; Spell Combat: Level 8; Buffing: Level 1; Buffing: Level 2; Buffing: Level 3; Buffing: Level 4; and 4 more.

### RynthCore toolbar windows (15 rows)

These are RynthCore's own windows (shortcut bars, selection, day/night timer, spell bar), which Pyreal doesn't have.

Rows: Interface: Shortcut bar; Interface: Shortcut bar size; Interface: Game panel buttons; Interface: Game panel buttons size; Interface: Selection; Interface: Selection size; Interface: Day/Night timer; Interface: Day/Night timer size; Interface: Spell bar; Interface: Shortcut bar 2; Interface: Shortcut bar 2 size; Interface: Shortcut bar 3; and 3 more.

### Theme and colours (13 rows)

Pyreal has its fixed colour schemes under Pyreal Options, but no RynthCore theme list, saved schemes or per-colour pickers.

Rows: Interface: RynthAi Dashboard Look; Interface: Theme; Interface: Save colours as; Interface: Saved scheme; Interface: Accent; Interface: Highlight; Interface: Background; Interface: Title bars; Interface: Buttons; Interface: Borders; Interface: Text; Interface: Muted text; and 1 more.

### Looting options (11 rows)

Pyreal has no loot mode, rare-only corpses, chest handling with the macro off, relock wait, jump or ground looting settings, and no loot priority boost.

Rows: Looting: Boost Loot Priority; Looting: Loot Mode; Looting: Loot Only Rare Corpses; Looting: Learn Unknown Spells; Looting: Pickup with macro off; Looting: Leave the chest open; Looting: Chest relock wait (s); Looting: Stop Looting When Pack Full; Looting: Jump When Looting; Looting: Jump Height; Looting: Loot Items On Ground.

### Attack power and height (10 rows)

The window can't set power, height or the Dirty Fighting rotation yet (the engine keeps power, height, missile_power, missile_height and dirty_fighting).

Rows: Combat: Use Recklessness; Combat: Melee Auto Power; Combat: Melee Power %; Combat: Melee Attack Height; Combat: Missile Auto Power; Combat: Missile Power %; Combat: Missile Attack Height; Combat: Dirty Fighting rotation; Combat: Effect order; Combat: Then attack.

### Buffing options (10 rows)

The window can't set Auto-Buff's timing and options yet (the engine keeps rebuff_minutes, refresh_minutes, cast_over_item_buffs and idle_minutes); Pyreal has no spell interval or buff item switch.

Rows: Buffing: Rebuff When Idle; Buffing: Rebuff With (seconds left); Buffing: Also Refresh Under (seconds left); Buffing: Idle Margin (minutes); Buffing: Cast buffs even when an item gives them; Buffing: Recast dispelled buffs in a fight; Buffing: Skip buffs this character can't use; Buffing: Use fellowship buffs in a fellowship; Buffing: Buff Spell Interval (ms); Buffing: Use Buff Items.

### Line of sight and arcs (9 rows)

Pyreal has no raycasting line of sight or missile arc settings to bind.

Rows: Combat: Enable Raycasting; Combat: Show Line of Sight; Combat: Use Arcs for Missile LoS; Combat: Bow; Combat: Crossbow; Combat: Atlatl; Combat: Magic Arc; Combat: Arc Clearance (m); Combat: LoS Debug Log.

### Loot timers (9 rows)

Pyreal paces its looting itself; it has no timers to set.

Rows: Looting: Optimized defaults; Looting: Inter-Item Delay; Looting: Content Settle; Looting: Empty Corpse Wait; Looting: Closing Delay; Looting: Assess Window; Looting: Loot Retry Timeout; Looting: Corpse Open Retry; Looting: Corpse Timeout.

### Nav marker display (9 rows)

Pyreal's Options has Navigation Markers (on or off and how far); breadcrumbs, thickness, height, slope, passability, labels and the guide line have no setting.

Rows: Navigation: Breadcrumbs; Navigation: Route Overlay; Navigation: Ring Thickness; Navigation: Line Thickness; Navigation: Height Offset; Navigation: Slope Sink; Navigation: Show Terrain Passability; Navigation: Waypoint Labels; Navigation: Guide Line.

### Targeting (9 rows)

The window can't set targeting yet (the engine keeps ranking, target_lock, selected_first and give_up_seconds); Pyreal has no melee-through-walls, debuff-all or blacklist settings.

Rows: Combat: Targeting; Combat: Target Lock; Combat: Fight the monster I select; Combat: Melee through walls; Combat: Debuff every monster in range before attacking; Combat: Attempts Before Blacklist; Combat: Blacklist Timeout (sec); Combat: No Progress Timeout (sec); Combat: Cast Settle (ms).

### Chat window minimal mode (8 rows)

Pyreal's chat windows have no minimal mode that hides their tabs and frame.

Rows: Interface: Minimal Mode: Every Chat Window; Interface: Minimal Mode: Main Chat; Interface: Minimal Mode: Chat 2; Interface: Minimal Mode: Chat 3; Interface: Minimal Mode: Chat 4; Interface: Minimal Mode: Chat 5; Interface: Minimal Mode: Chat 6; Interface: Minimal Mode: Chat 7.

### Hiding the retail interface (8 rows)

Pyreal draws its own interface in place of the retail one; it has no switch to hide single retail pieces or to turn its loot window on and off.

Rows: Interface: Hide retail radar; Interface: Hide retail power bar; Interface: Hide retail vitals bar; Interface: Hide retail toolbar; Interface: Hide retail spell bar; Interface: Rynth loot window; Interface: Hide AC's loot window; Interface: AC's own bags.

### Safety stops (8 rows)

Pyreal has no setting to escape acid and lava, leave the game on death, stop on missing components or a full pack, or warn about components.

Rows: General: Escape Acid and Lava; General: Leave Game On Death; General: Stop Macro On No Components; General: Show No Components Warning; General: Recall When Low On Components; General: Low Tapers At; General: Low Scarabs At; General: Stop Macro When Pack Full.

### AutoVendor (7 rows)

Pyreal's Auto-Sell makes vendor trips by its own rules; it has no AutoVendor switch with test mode, buy and sell halves or merchant info.

Rows: Vendoring: Enabled; Vendoring: Test Mode (only print what it would do); Vendoring: Buy; Vendoring: Sell; Vendoring: Only Sell From Main Pack; Vendoring: Show Merchant Info; Vendoring: Think When Finished.

### Environment hits (7 rows)

Pyreal has no response to missiles or spells hitting the environment.

Rows: Combat: Missile Response; Combat: Magic Response; Combat: Hits to trip; Combat: Window (s); Combat: Move closer by (m); Combat: Closest (m); Combat: Skip target (s).

### Salvage timers (7 rows)

Pyreal paces its salvaging itself; it has no timers to set.

Rows: Inventory: Open (First); Inventory: Open (Fast); Inventory: Add Item (First); Inventory: Add Item (Fast); Inventory: Salvage Click; Inventory: Result (First); Inventory: Result (Fast).

### Steering tuning (7 rows)

Pyreal steers by its own movement code, with no turn angles, dead zone, lookahead or turn rate to set.

Rows: Navigation: Stop & Turn Angle; Navigation: Resume Run Angle; Navigation: Dead Zone; Navigation: Sweep Detect Mult; Navigation: Lookahead (yd); Navigation: Turn Rate (deg/s); Navigation: Post-Portal Delay (s).

### Window layout memory (7 rows)

Pyreal remembers its windows' places itself, but has no per-character layout switch, layout for new characters or bring-back button to bind these to.

Rows: Interface: Remember Open Windows and Positions; Interface: Panel Layout Per Character; Interface: Layout for New Characters; Interface: Reset This Character's Layout; Interface: Pop-outs Return to Their Last Spot; Interface: Bring Windows Back; Interface: Save Layout Now.

### Default attack spell shapes (6 rows)

Pyreal chooses a spell's shape by its monster rules and weakness; it has no default shape switches to bind.

Rows: Spell Combat: Use streaks instead of bolts; Spell Combat: Use arcs instead of bolts; Spell Combat: Use blasts instead of bolts; Spell Combat: Use bolts; Spell Combat: Use rings when monsters crowd; Spell Combat: Use walls when monsters line up.

### Dungeon patrol (6 rows)

Pyreal's dungeon patrol is not in the window yet: its Roam an Area visits a dungeon's rooms by its own rules, with no coverage, sight, dead end or wall settings.

Rows: Navigation: Coverage; Navigation: Sight Distance (yd); Navigation: Skip Dead Ends Up To (cells); Navigation: Avoid Lava/Acid Floors; Navigation: Distance From Walls (yd); Navigation: Walk Into Rooms From (yd).

### Frame limit and video patch (6 rows)

Pyreal has no frame limit or background-drawing patch of RynthCore's kind; its graphics options are under Pyreal Options.

Rows: Game Client: Enable FPS Limit; Game Client: Focused FPS; Game Client: Background FPS; Game Client: Video patch; Game Client: Frame cap while patched; Game Client: Background Identify.

### Kits and potions (6 rows)

The window can't set potion use, field rations, kit modes or kit success yet (the engine keeps min_chance for kits).

Rows: Recharge: Use Potions; Recharge: Make Field Rations Below; Recharge: Use Kits In Magic Mode; Recharge: Peace Mode For Kits; Recharge: Kit Min Success %; Recharge: Stamina Kit Min Success %.

### Tier 2 movement (6 rows)

Pyreal has no second movement tier (RynthAi's engine leaves these unread).

Rows: Navigation: Speed; Navigation: Walk Within (yd); Navigation: Stop Distance (yd); Navigation: Reissue Timeout (ms); Navigation: Max Range (yd); Navigation: Max Landblock Dist.

### Navmesh view (5 rows)

Pyreal has no navmesh and no RynthNav to draw one.

Rows: Navigation: Show Navmesh; Navigation: Green Floor; Navigation: Red Walls; Navigation: Mesh Radius (m); Navigation: Mesh Detail (triangles).

### Weapon swaps (5 rows)

Pyreal has no weakness swap gain, swap settle time or dual-wield preference; it keeps a weapon under a target health percent, which the window can't set yet.

Rows: Combat: Weakness Swap Min Gain %; Combat: No Swap Under Target Health %; Combat: Wait After Target Switch (ms); Combat: Prefer Dual Wield; Combat: Off-hand Default.

### Your own corpse (5 rows)

Pyreal has no recover-corpse or travel-back settings or the corpse commands behind these buttons.

Rows: Looting: Recover My Corpse; Looting: Travel Back To My Corpse; Looting: Where Is My Corpse; Looting: Go To My Corpse; Looting: Stop Going To My Corpse.

### Autostack and autocram (4 rows)

Pyreal's Tidy sorts the packs, but has no autostack or autocram switches or floating inventory HUDs.

Rows: Inventory: Enable Autostack; Inventory: Enable Autocram; Inventory: Tidy Packs Now; Inventory: Floating HUDs.

### Logging (4 rows)

Pyreal logs through its own log files; it has no debug-to-chat switch, daily RynthAi log or log folder buttons.

Rows: Diagnostics: Debug to chat; Diagnostics: Daily RynthAi log file; Diagnostics: Log Folder; Diagnostics: Old Log Files.

### Login behaviour (4 rows)

Pyreal has no setting to start the macro or a patrol at login, to resume a meta after a reload or to yield to VTank.

Rows: General: Start Macro On Login; General: Patrol On Login; General: Resume Meta After Reload; General: Yield to VTank.

### Opening doors on a route (4 rows)

Pyreal has no door opening or unlocking while it navigates.

Rows: Navigation: Open Doors While Navigating; Navigation: Door Detection Range (yd); Navigation: Only Doors On My Path; Navigation: Auto-Unlock Doors.

### Ring, blast and wall overrides (4 rows)

The window can't set the ring, blast or wall target counts and the wall range yet (the engine keeps ring_targets, blast_targets, wall_range and wall_targets).

Rows: Spell Combat: Min Ring Targets; Spell Combat: Min Blast Targets; Spell Combat: Wall Range (yd); Spell Combat: Min Wall Targets.

### Spell casting options (4 rows)

Pyreal has no attack spell delay, dispel self, dispel items or mana charge options.

Rows: Spell Combat: Attack Spell Delay (ms); Spell Combat: Cast Dispel Self; Spell Combat: Use Dispel Items; Spell Combat: M. Charges When Off.

### Disconnect and reload handling (3 rows)

Pyreal has no close-on-disconnect or held-reload behaviour (there is no RynthCore engine reload).

Rows: Game Client: Close Client on Server Disconnect; Game Client: Hold reloads while in the world; Game Client: Give up holding after (min).

### Recall on death (3 rows)

The window can't set Keep Hunting's recall after a death yet (the engine keeps recall_after_death, recall_spell and recall_item).

Rows: General: Recall On Death; General: Recall Spell; General: Recall Item.

### RynthCore toolbar (3 rows)

Pyreal has no RynthCore icon bar, so there is no size, row or icon count to set.

Rows: Interface: Toolbar; Interface: Toolbar Rows; Interface: Toolbar Icons Per Row.

### RynthVision nameplates (3 rows)

These belong to the RynthVision plugin, which Pyreal doesn't have; its health bars are set under Pyreal Options.

Rows: Interface: Show Target Stamina / Mana; Interface: Lock your vitals plate; Interface: Grey out what debuffs take.

### Summoning pets (3 rows)

Pyreal has these on the Monsters window's DEFAULT page; the window can't set them yet.

Rows: Combat: Summon Pets; Combat: Pet Min Monsters; Combat: Pet Range.

### UI frame cost log (3 rows)

Pyreal's Client Monitor shows frame times; it has no slow-frame log with a threshold.

Rows: Diagnostics: Time the UI frame's parts; Diagnostics: Slow frame (ms); Diagnostics: Breakdown.

### Aetheria unboxing (2 rows)

Pyreal has no automatic Aetheria unboxing.

Rows: Inventory: Unbox Aetheria When Idle; Inventory: Unbox Aetheria Now.

### Fellowship management (2 rows)

Pyreal has no automatic fellowship management.

Rows: General: Auto Fellowship Management; General: Open fellowship on create.

### Game window (2 rows)

Pyreal is its own window and has no Asheron's Call client window, so there is no borderless mode or saved game window position to set.

Rows: Game Client: Borderless Windowed; Game Client: Remember Game Window Position.

### Hotkeys editor (2 rows)

Pyreal binds keys on its own Key Bindings page (Pyreal Options), a different list of actions; RynthAi's hotkey list and the Insert UI toggle have no equal.

Rows: Hotkeys: Insert Key Releases the UI; Hotkeys: Hotkeys.

### Idle peace mode and re-arming (2 rows)

Pyreal's Auto-Combat has no peace mode when idle or put-weapons-back after heals.

Rows: General: Peace Mode When Idle; General: Weapons Back After Heals.

### Item info (2 rows)

Pyreal's assess-on-hover options are under Pyreal Options; this describe-on-select switch and its options have no setting.

Rows: Inventory: Describe Items When Selected; Inventory: Item Info Options.

### Loot by name (2 rows)

Pyreal has no list of names to open or pick up.

Rows: Looting: Names; Looting: Radius (yd).

### Pull away (kite) (2 rows)

Pyreal has these on the Monsters window's DEFAULT page; the window can't set them yet.

Rows: Combat: Pull Distance (m); Combat: Tag Before Fleeing.

### Salvage options (2 rows)

Pyreal has no setting to combine bags during salvage or to salvage without the panel.

Rows: Inventory: Combine Bags During Salvage; Inventory: Salvage Without The Panel.

### Variable power (2 rows)

The window can't set the variable power range yet (the engine keeps variable_power_min and variable_power_max).

Rows: Combat: Variable Min %; Combat: Variable Max %.

### Vendor open retries (2 rows)

Pyreal opens vendors itself, with no tries or wait to set.

Rows: Vendoring: Tries; Vendoring: Time Between Tries (ms).

### AC's own bags (1 rows)

Pyreal has its own pack windows, with no retail bags to switch to.

Rows: Inventory: AC's own bags.

### Approach range (1 rows)

Pyreal has no approach range (RynthAi's own engine leaves it unread).

Rows: Ranges: Approach Range.

### Buff profiles (1 rows)

Pyreal picks a buff profile under Loaded files (the RynthAi panel); there is no Spells window button to open it.

Rows: Buffing: Buff Profiles.

### Buffs left out (1 rows)

Pyreal has no list of the buffs the character can't use.

Rows: Buffing: Buffs Left Out.

### Corpse minimum range (1 rows)

Pyreal has a corpse range (the maximum) but no minimum.

Rows: Ranges: Corpse Min (yd).

### Disengage range (1 rows)

The window can't set the disengage range yet (the engine keeps it as disengage).

Rows: Ranges: Disengage Range.

### Give interval (1 rows)

Pyreal has no give queue interval to set.

Rows: Inventory: Give Interval (ms).

### Missile ammo crafting (1 rows)

Pyreal does not craft missile ammunition.

Rows: Combat: Enable Missile Crafting.

### Native attack (1 rows)

Pyreal has no switch for the game's own attack.

Rows: Combat: Use Native Attack.

### Navigation priority (1 rows)

Pyreal has no priority boost for navigation.

Rows: Navigation: Boost Nav Priority.

### Rejoining a route (1 rows)

Pyreal has no setting for where to rejoin a route.

Rows: Navigation: Go To Closest Waypoint.

### Server pick (1 rows)

Pyreal picks its server on the connect screen; this list of servers and settings plugins is RynthCore's.

Rows: Game Client: Server.

### Trace categories (1 rows)

Pyreal has no per-category trace levels.

Rows: Diagnostics: Categories.

### Vaulted dungeons (1 rows)

Pyreal has no vaulted dungeon feature.

Rows: General: Vaulted Dungeons.

