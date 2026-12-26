# WildStar Client Specification Index (Build 16042)

Generated 2026-12-13, updated by hand since (last recount 2026-12-25), from `spec/protocol/`, `spec/rules/` and the client's message registry (`FUN_14006c290` / `FUN_1400a8190`, `WildStar64.exe` build `16042`).

> Derived only from the client binary, its `.tbl` tables, its stock UI Lua/XML and real-client captures (see [`README.md`](README.md)).

## Coverage

| Metric | Count | Detail |
|---|---|---|
| Registered + transport opcodes | **1135** | 1132 registered by the client + transport (`0x0000`–`0x0002`) |
| Specified (`spec/protocol/0x*.md`) | **977** | **86.1%** (`verified`: 261, `derived`: 711, `complete`: 4, `partial`: 1) |
| Specified, by direction | | `C2S`: 339, `S2C`: 638 |
| Specs with **0** `[unproven]` / `unknown_` fields | **879** | 90.0% of specs fully named |
| Specs with remaining `[unproven]` / `unknown_` fields | **98** | listed below |
| **Not yet specified** | **158** | **64** with a known world handler, sender or Lua binding; 94 other |
| Topic docs (`spec/protocol/_*.md`) | **20** | |
| Game rule specs (`spec/rules/`) | **70** | |

Full machine-readable tables: [`INDEX-opcodes.tsv`](INDEX-opcodes.tsv) · [`INDEX-opcodes.json`](INDEX-opcodes.json)

## Game Rules and Topic Docs

- **Client Lua API bindings:** **3492** luaL_Reg entries in the client binary across **2898** distinct function/method names (most-overloaded: `__eq` (52), `__gc` (47), `GetName` (21), `GetId` (18), `GetType` (11), `GetTitle` (8), `new` (7), `PrepareInfractionReport` (7), `ShowHintArrow` (6), `__tostring` (6)). The catalogue is `docs/lua_api_catalogue.md`.

### Game Rule Specs (`spec/rules/`)

| File | Title | Status | Lines | Client Fns | Tables | Opcodes Cited |
|---|---|---|---:|---:|---|---|
| [`rules/README.md`](rules/README.md) | Client-Derived Game Rules Overview | `derived` | 283 | 10 | GameFormula.tbl, UnitProperty2.tbl | `0x0061`, `0x0096`, `0x0097`, `0x009A`, `0x00A9`, `0x00AA` ... |
| [`rules/audio.md`](rules/audio.md) | Audio (sound banks, media, events, mixing, volumes, and the zones' music and ambience) | `verified` | 397 | 58 | SoundEvent.tbl, SoundContext.tbl, SoundUIContext.tbl ... | `0x0845` |
| [`rules/challenges.md`](rules/challenges.md) | Client Challenges, Medals, Timers, Sharing, Challenge Reward Tracks, Zone Completion, and UI Presentation (Phase 1) | `derived` | 412 | 75 | AccountItem.tbl, Challenge.tbl, ChallengeTier.tbl ... | `0x0001`, `0x0002`, `0x00A9`, `0x00AA`, `0x00C5`, `0x00C6` ... |
| [`rules/combat-formulas.md`](rules/combat-formulas.md) | Combat Formulas, Stat Ratings, Diminishing Returns, Mitigation, Tooltips, and PvP | `derived` | 362 | 55 | GameFormula.tbl, UnitProperty2.tbl, Spell4.tbl ... | `0x0262`, `0x07F4`, `0x07F8`, `0x0908`, `0x090A`, `0x093A` |
| [`rules/creature-combat-cadence.md`](rules/creature-combat-cadence.md) | Creature Auto-Attack Cadence, Swing Animation & Dungeon Trash Aggro Audit | `derived` | 387 | 35 | CCStateAdditionalData.tbl, CCStates.tbl, Class.tbl ... | `0x0247`, `0x07F4`, `0x07FE`, `0x07FF`, `0x0804`, `0x0876` ... |
| [`rules/creature-presentation.md`](rules/creature-presentation.md) | Creature and NPC Presentation, Models, Scale, Nameplates, Modes, Emotes, Idle Animations, Corpses, and Loot Sparkle (Phase 1) | `derived` | 651 | 121 | Creature2.tbl, Creature2Action.tbl, Creature2ActionSet.tbl ... | `0x0061`, `0x0097`, `0x0098`, `0x00B3`, `0x014E`, `0x014F` ... |
| [`rules/creature-stats.md`](rules/creature-stats.md) | Creature Stat Synthesis by Level, Archetype, Difficulty, Tier, and Resist | `derived` | 247 | 9 | Creature2.tbl, CreatureLevel.tbl, Creature2ArcheType.tbl ... | `0x0262`, `0x0937`, `0x0938`, `0x093A` |
| [`rules/death-and-resurrection.md`](rules/death-and-resurrection.md) | Death, Resurrection, Instance Return, Durability & Repair | `derived` | 429 | 41 | Class.tbl, Creature2.tbl, GameFormula.tbl ... | `0x00AD`, `0x00E4`, `0x00FC`, `0x0100`, `0x0111`, `0x014C` ... |
| [`rules/dispels.md`](rules/dispels.md) | Dispels, Cleanses, Purges, Buff Cancellation, and Aura Removal (Phase 1) | `derived` | 313 | 43 | Spell4.tbl, Spell4Base.tbl, Spell4Effects.tbl ... | `0x00D5`, `0x0247`, `0x038C`, `0x07F4`, `0x07F5`, `0x07F7` ... |
| [`rules/doors-and-barriers.md`](rules/doors-and-barriers.md) | Static Map/Dungeon Props, Boss Barriers, Doors, and Collision Planes (Stormtalon's Lair World 382) | `derived` | 404 | 58 | ClientEvent.tbl, ClientEventAction.tbl, Creature2.tbl ... | `0x00AD`, `0x021D`, `0x0228`, `0x0262`, `0x0355`, `0x0356` ... |
| [`rules/encounter-alerts.md`](rules/encounter-alerts.md) | Encounter Alert Banners, Datachron Chat Lines & Boss Barks | `derived` | 309 | 46 | StoryPanel.tbl, LocalizedText.tbl, ChatChannel.tbl ... | `0x0178`, `0x01C6`, `0x01CA`, `0x0738`, `0x073A`, `0x0753` ... |
| [`rules/experience.md`](rules/experience.md) | Experience, Con Differentials, Quest XP, Elder Points, and Path XP | `derived` | 245 | 13 | XpPerLevel.tbl, LevelDifferentialAttribute.tbl, Quest2.tbl ... | `0x01A4`, `0x01AC`, `0x091B`, `0x092C` |
| [`rules/forced-movement.md`](rules/forced-movement.md) | Forced Movement, Leaps, Dashes, Knockbacks & Pulls | `derived` | 456 | 46 | CCStates.tbl, Creature2DisplayInfo.tbl, GameFormula.tbl ... | `0x0002`, `0x0096`, `0x00DE`, `0x0100`, `0x0102`, `0x015C` ... |
| [`rules/group-finder.md`](rules/group-finder.md) | Content Finder, Bot-Assisted Group Queueing, Dungeon Instance Lifecycle, Medals, and Loot Roll Ordering (Phase 1) | `derived` | 797 | 143 | Class.tbl, Creature2.tbl, GameFormula.tbl ... | `0x0001`, `0x0002`, `0x0061`, `0x00AD`, `0x00B5`, `0x00D2` ... |
| [`rules/ability-windows.md`](rules/ability-windows.md) | The Action Set Builder and its AMPs page (what the client answers the stock windows) | `derived` | 110 | 22 | Spell4TierRequirements.tbl, SpellLevel.tbl, EldanAugmentation.tbl | `0x00B1`, `0x00B2`, `0x0152`, `0x0175`, `0x019D`, `0x01A3` ... |
| [`rules/housing.md`](rules/housing.md) | Player Housing, Skyplots, FABkits, Decor, Rested XP, Visiting & Communities (Level 1–20) | `derived` | 566 | 102 | ColorShift.tbl, GameFormula.tbl, HousingBuild.tbl ... | `0x00C9`, `0x00D8`, `0x00D9`, `0x010E`, `0x0148`, `0x017F` ... |
| [`rules/interaction-windows.md`](rules/interaction-windows.md) | Interaction Windows and the Event_Cancel* Globals | `derived` | 100 | 7 | | `0x07EA` |
| [`rules/item-data.md`](rules/item-data.md) | The Item library, Game.ItemData and the item record | `derived` | 142 | 28 | Item2.tbl, Item2Type.tbl, Item2Category.tbl ... | `0x00CA`, `0x0111`, `0x0148`, `0x017F`, `0x01A7`, `0x025E` ... |
| [`rules/key-bindings.md`](rules/key-bindings.md) | Key Bindings and GetKeyBinding | `derived` | 69 | 8 | InputAction.tbl | `0x056F` |
| [`rules/launch-pads-and-model-poses.md`](rules/launch-pads-and-model-poses.md) | Launch Pads, Skinned Prop Poses, Ground-Normal Alignment & SetRotation 3D Gating (STL World 382) | `derived` | 268 | 26 | Creature2.tbl, Creature2DisplayGroupEntry.tbl, Creature2DisplayInfo.tbl ... | `0x0000`, `0x0100`, `0x0112`, `0x0132`, `0x0134`, `0x0262` ... |
| [`rules/locomotion.md`](rules/locomotion.md) | Non-Player & Remote-Player Locomotion, Gears, SetState / SetMode & Minimal Server Commands | `derived` | 369 | 47 | Creature2DisplayInfo.tbl, GameFormula.tbl, ModelSequence.tbl ... | `0x0100`, `0x015C`, `0x0262`, `0x037E`, `0x0636`, `0x0637` ... |
| [`rules/login-and-realm-select.md`](rules/login-and-realm-select.md) | The login, error and realm-select screens and the moves between the screens before the world | `derived` | 245 | 61 | LocalizedText.tbl, SoundContext.tbl, RealmDataCenter.tbl ... | `0x0003`, `0x0241`, `0x036A`, `0x03DB`, `0x03E1`, `0x058F` ... |
| [`rules/lore.md`](rules/lore.md) | Lore Collection — Datacubes, Chronicles, Volume-Linked Journals, Checklist Bits, 0x00AD Persistence & Per-Player Exhaustion | `derived` | 346 | 78 | Creature2.tbl, Datacube.tbl, DatacubeVolume.tbl ... | `0x0097`, `0x00AD`, `0x00B3`, `0x00E0`, `0x00E1`, `0x00E2` ... |
| [`rules/map-transfers.md`](rules/map-transfers.md) | Map Transfers, Load-Screen Gates, Underwater Teleport Grey-Void Diagnosis & Swim-Mode Reset | `derived` | 401 | 64 | GameFormula.tbl, Hazard.tbl, MatchingGameMap.tbl ... | `0x0061`, `0x00AD`, `0x00E0`, `0x00F1`, `0x00F2`, `0x00FC` ... |
| [`rules/map-zones.md`](rules/map-zones.md) | Map Zones and GetCurrentZoneMap | `derived` | 238 | 14 | MapZone.tbl, MapContinent.tbl, MapZoneHex.tbl ... | |
| [`rules/money-and-loot.md`](rules/money-and-loot.md) | Itemization Curves, Currencies, Quest Cash, Vendor Pricing, Durability, Salvage, and Loot | `derived` | 237 | 20 | GameFormula.tbl, CurrencyType.tbl, AccountCurrencyType.tbl ... | `0x0151`, `0x092C` |
| [`rules/mounts-and-taxis.md`](rules/mounts-and-taxis.md) | Mounts, Mount Bar, Riding Progression & Client-Side Taxis (Level 1–20) | `derived` | 491 | 77 | Creature2.tbl, Creature2DisplayGroupEntry.tbl, Creature2DisplayInfo.tbl ... | `0x0098`, `0x009A`, `0x00AD`, `0x00FF`, `0x0111`, `0x0129` ... |
| [`rules/nameplate-placement.md`](rules/nameplate-placement.md) | Nameplate and Unit-Frame Placement for Remote Units, 3D Model Attachments, Scale, and Relog / AOI Ordering (Phase 1) | `derived` | 358 | 66 | CCStates.tbl, Creature2.tbl, Creature2DisplayGroupEntry.tbl ... | `0x0061`, `0x00AD`, `0x00F1`, `0x00F2`, `0x0171`, `0x0172` ... |
| [`rules/paths.md`](rules/paths.md) | Client Player Paths — Settler Builds & Buffs, Explorer Vistas / Surveys / Hunts, Scientist Scanbot & Datacubes, and Soldier Holdouts (Phase 1) | `derived` | 664 | 135 | CharacterTitle.tbl, CommunicatorMessages.tbl, Creature2.tbl ... | `0x0097`, `0x0099`, `0x00AD`, `0x00B3`, `0x00E0`, `0x00E1` ... |
| [`rules/phasing.md`](rules/phasing.md) | Quest-State Phasing, Plane Shifts, Group Visibility & Environment Triggers (Phase 1) | `derived` | 448 | 70 | WorldLocation2.tbl, Prerequisite.tbl, PrerequisiteType.tbl ... | `0x0171`, `0x0172`, `0x0188`, `0x019B`, `0x0262`, `0x0355` ... |
| [`rules/public-events.md`](rules/public-events.md) | Client Public Events, Live Events, Objective Types, Timers, Scoring, Medals, Scoreboards, and UI Presentation (Phase 1) | `derived` | 731 | 158 | Achievement.tbl, GameFormula.tbl, LiveEvent.tbl ... | `0x0001`, `0x00D6`, `0x00F1`, `0x0100`, `0x0112`, `0x0113` ... |
| [`rules/tutorials.md`](rules/tutorials.md) | Tutorials: Popups, Callouts, What Raises Them and What Is Remembered | `derived` | 112 | 12 | Tutorial.tbl, TutorialPage.tbl, TutorialLayout.tbl, TutorialAnchor.tbl |
| [`rules/quests.md`](rules/quests.md) | Client Quest System, Objective Types, Tracker, Checklists, Timers, Escorts, Communicator, Share, and Abandon (Phase 1) | `derived` | 692 | 116 | Quest2.tbl, QuestObjective.tbl, QuestObjectiveChecklistItem.tbl ... | `0x0001`, `0x0002`, `0x0098`, `0x0100`, `0x012C`, `0x0171` ... |
| [`rules/regen-and-resources.md`](rules/regen-and-resources.md) | Regeneration, Shields, Focus, Cooldowns, Innate Class Resources, and Sprint | `derived` | 153 | 12 | UnitProperty2.tbl, GameFormula.tbl, Class.tbl ... | `0x016F`, `0x019F`, `0x0262`, `0x07F8`, `0x0935`, `0x0937` ... |
| [`rules/spell-animation.md`](rules/spell-animation.md) | Spell Animations (VisualEffect types 0, 5 and 6: sequences and models on units and in the world) | `derived` | 106 | 19 | Spell4Visual.tbl, Spell4VisualGroup.tbl, VisualEffect.tbl ... | `0x07F4`, `0x07F9`, `0x07FA`, `0x07FD`, `0x07FE`, `0x07FF` |
| [`rules/spell-effects.md`](rules/spell-effects.md) | Client Spell Effects, Crowd Control, Forced Movement, Shields/Absorbs, Stealth, Auras, and Combat Floaters (Phase 1) | `derived` | 582 | 87 | Spell4.tbl, Spell4Base.tbl, Spell4Effects.tbl ... | `0x00C3`, `0x00C4`, `0x00DE`, `0x0109`, `0x015C`, `0x0169` ... |
| [`rules/spell-tooltips.md`](rules/spell-tooltips.md) | Spell Tooltip Getters (Game.Spell) | `derived` | 302 | 26 | Spell4.tbl, Spell4Base.tbl, Spell4TargetMechanics.tbl ... | `0x0914` |
| [`rules/spell-visuals-and-beams.md`](rules/spell-visuals-and-beams.md) | Aura Spell4Visual Attachment, Late-Viewer 0x0262.entries_c8, Caster-to-Target Channel Beams, and InvisibleMan.m3 Visual Carriers | `derived` | 354 | 46 | Spell4.tbl, Spell4Base.tbl, Spell4TargetMechanics.tbl ... | `0x0262`, `0x0355`, `0x0638`, `0x07F4`, `0x07FE`, `0x07FF` ... |
| [`rules/clutter.md`](rules/clutter.md) | Ground clutter: which grass grows where, how it is drawn, and the wind that moves it | `derived` | 198 | 22 | WorldClutter.tbl, WorldLayer.tbl, Wind.tbl, WindSpawn.tbl | `0x050E` |
| [`rules/structure-dgn.md`](rules/structure-dgn.md) | Buildings (.dgn): the structure, its dressings, and how a map places them | `verified` | 243 | 32 | WorldSky.tbl, WorldZone.tbl, ModelSequence.tbl |  |
| [`rules/sun-shadows.md`](rules/sun-shadows.md) | Sun shadows: the shadow map, what casts into it, how the light pass reads it, and the shadows baked into the map | `derived` | 177 | 11 |  |  |
| [`rules/telegraphs.md`](rules/telegraphs.md) | Client Ground Telegraphs, Anchoring Modes & Multi-Phase Spells | `derived` | 302 | 37 | GameFormula.tbl, Race.tbl, Spell4.tbl ... | `0x07F4`, `0x07F9`, `0x07FA`, `0x07FD`, `0x07FE`, `0x07FF` ... |
| [`rules/text-formatter.md`](rules/text-formatter.md) | Text Formatter ("Weasel" strings) | `derived` | 246 | 47 | Spell4.tbl, Spell4Base.tbl, Spell4Effects.tbl ... |  |
| [`rules/threat-and-aggro.md`](rules/threat-and-aggro.md) | Threat, Aggro, Leash/Evade & In-Combat Client Rules | `derived` | 386 | 50 | CCStateAdditionalData.tbl, CCStates.tbl, Creature2.tbl ... | `0x00B1`, `0x0151`, `0x0174`, `0x0183`, `0x0185`, `0x01A2` ... |
| [`rules/tradeskills.md`](rules/tradeskills.md) | Tradeskills, Crafting Flows (Coordinate Grid, Additives, Circuit Overcharge), Gathering & Tier Progression (Tiers 1–2, Level <= 20) | `derived` | 651 | 104 | Tradeskill.tbl, TradeskillTier.tbl, TradeskillSchematic2.tbl ... | `0x00AE`, `0x00AF`, `0x00E3`, `0x0111`, `0x012A`, `0x0184` ... |
| [`rules/ui-lifecycle.md`](rules/ui-lifecycle.md) | UI Addon Lifecycle, Apollo.LoadForm, CharacterCreated & Class Innate (R) Action-Bar Button | `derived` | 371 | 75 | Class.tbl, GameFormula.tbl, Prerequisite.tbl ... | `0x0061`, `0x00AD`, `0x00F2`, `0x0111`, `0x016F`, `0x0176` ... |
| [`rules/action-bar-button.md`](rules/action-bar-button.md) | The ActionBarButton's Paint, States and Mouse | `derived` | 302 | 29 | InputAction.tbl, Prerequisite.tbl, PrerequisiteType.tbl ... |  |
| [`rules/ability-queue.md`](rules/ability-queue.md) | The Ability Queue (casting before a cast or a cooldown has ended) | `partial` | 159 | 18 | Spell4.tbl, Spell4CastResult.tbl | `0x0097`, `0x009A`, `0x009B`, `0x017E`, `0x04DB`, `0x07FC` ... |
| [`rules/global-cooldown.md`](rules/global-cooldown.md) | The Global Cooldown (started, changed and dropped by the client) | `derived` | 117 | 15 | Spell4.tbl, Spell4Effects.tbl, SpellCoolDown.tbl ... | `0x0097`, `0x009A`, `0x009B`, `0x009D`, `0x04DB`, `0x07FC` ... |
| [`rules/bag-window.md`](rules/bag-window.md) | The Bag Window (slots, sorting, clicks, drags and item use) | `derived` | 208 | 37 |  | `0x00B6`, `0x0111`, `0x012A`, `0x0149`, `0x015E`, `0x017D` ... |
| [`rules/item-slot-window.md`](rules/item-slot-window.md) | The Item Slot Window (one equipped slot) | `derived` | 138 | 24 |  | `0x0182` |
| [`rules/matrix-window.md`](rules/matrix-window.md) | The Matrix Window (the Primal Matrix's hex graph) | `derived` | 267 | 25 | PrimalMatrixNode.tbl |  |
| [`rules/costume-window.md`](rules/costume-window.md) | The Costume Window (3D models inside windows) | `partial` | 247 | 34 | Creature2.tbl, Creature2DisplayGroupEntry.tbl, Creature2DisplayInfo.tbl ... |  |
| [`rules/movies.md`](rules/movies.md) | Movies (Bink 2 videos in windows and on the whole screen) | `partial` | 248 | 42 | BinkMovie.tbl, BinkMovieSubtitle.tbl, GameFormula.tbl ... | `0x00DC`, `0x07DD` |
| [`rules/cinematics.md`](rules/cinematics.md) | Scripted Cinematics (the scenes the server lays out and the client plays in the world) | `partial` | 319 | 66 | Cinematic.tbl, CinematicRace.tbl, Creature2.tbl ... | `0x0210` to `0x0232`, `0x071D` to `0x0721` |
| [`rules/character-customization.md`](rules/character-customization.md) | Character Customization (looks, face sliders, slider codes) | `derived` | 294 | 52 | CharacterCreation.tbl, CharacterCreationPreset.tbl, CharacterCustomization.tbl ... | `0x0117`, `0x025B`, `0x0262`, `0x0931` |
| [`rules/screen-model-stage.md`](rules/screen-model-stage.md) | The Screen-Model Stage (the PreGame screens' 3D scene and its actors) | `partial` | 282 | 61 | CharacterCreation.tbl, CharacterCreationArmorSet.tbl, Item2.tbl ... |  |
| [`rules/model-lights.md`](rules/model-lights.md) | The Lights That Models Carry (point, cone and beam lights of the .m3) | `partial` | 176 | 14 |  |  |
| [`rules/ui-tooltips.md`](rules/ui-tooltips.md) | UI Tooltips (which window's shows, when, where and how it is drawn) | `derived` | 155 | 34 |  |  |
| [`rules/zone-map-window.md`](rules/zone-map-window.md) | The Zone Map Window (what it draws, in which order and from what) | `partial` | 295 | 34 | MapZone.tbl, MapContinent.tbl, MapZoneHex.tbl ... |  |
| [`rules/text-layout.md`](rules/text-layout.md) | Text Layout (glyph advances, line breaks and placement) | `derived` | 127 | 10 |  |  |
| [`rules/window-drawing.md`](rules/window-drawing.md) | Drawing Windows (sprite pieces, clipping and depth) | `derived` | 184 | 17 |  |  |
| [`rules/progress-bar.md`](rules/progress-bar.md) | The Progress Bar (Apollo.ProgressBar) | `derived` | 137 | 24 |  |  |
| [`rules/buff-windows.md`](rules/buff-windows.md) | The Buff Windows (BuffContainerWindow and BuffWindow) | `derived` | 85 | 19 |  | `0x0802` |
| [`rules/ui-controls.md`](rules/ui-controls.md) | UI Controls (which button is checked, and the colours of labels, prompts, rows and markup) | `partial` | 78 | 5 |  |  |
| [`rules/vehicles.md`](rules/vehicles.md) | Client Vehicle, Mount, Seat, Vehicle Bar, and Phase-1 Vehicle Quest Rules (Including World 3460 Novice Tutorial) | `derived` | 611 | 90 | ActionBarShortcutSet.tbl, Challenge.tbl, Cinematic.tbl ... | `0x0096`, `0x00FB`, `0x00FC`, `0x0100`, `0x016B`, `0x016C` ... |
| [`rules/camera.md`](rules/camera.md) | The Player's Camera in the World | `derived` | 131 | 14 |  |  |
| [`rules/generic-unlocks.md`](rules/generic-unlocks.md) | Generic Unlocks | `derived` | 111 | 19 | GenericUnlockEntry.tbl, GenericUnlockSet.tbl, Item2.tbl | `0x0400`, `0x0981`, `0x0982`, `0x0983`, `0x0984`, `0x0985` |
| [`rules/interaction.md`](rules/interaction.md) | Interacting with units: the activation table, the interact target and what an activation sends | `derived` | 256 | 40 |  | `0x0097`, `0x0098`, `0x00B3`, `0x00E4`, `0x0103`, `0x014F` ... |
| [`rules/full-screen-effects.md`](rules/full-screen-effects.md) | Full Screen Effects (low health, blindness and other overlays) | `derived` | 131 | 17 | FullScreenEffect.tbl, GameFormula.tbl, CCStateAdditionalData.tbl, Spell4Effects.tbl | `0x021A`, `0x0223` |
| [`rules/particles.md`](rules/particles.md) | M3 Particle Emitters and Ribbons | `partial` | 1061 | 83 |  |  |
| [`rules/prerequisites.md`](rules/prerequisites.md) | The Prerequisite Checker and the Level-Up Unlocks That Ask It | `partial` | 108 | 21 | Prerequisite.tbl, PrerequisiteType.tbl, LevelUpUnlock.tbl ... |  |
| [`rules/store-ui.md`](rules/store-ui.md) | The In-Game Store's UI Environment | `partial` | 108 | 19 |  | `0x0966`, `0x0967`, `0x0988` |
| [`rules/ui-events.md`](rules/ui-events.md) | Apollo events the client fires for units, items, money, death and loot | `derived` | 156 | 46 |  | `0x0061`, `0x00AD`, `0x00B2`, `0x00BA`, `0x00BC`, `0x00BD` ... |
| [`rules/unit-highlight.md`](rules/unit-highlight.md) | The unit under the mouse: the selection model, the outline switch and the models' highlight colours | `partial` | 102 | 17 |  |  |
| [`rules/fog.md`](rules/fog.md) | The world's fog, and the land past the view distance | `derived` | 173 | 4 | WorldWaterFog.tbl |  |
| [`rules/post-process.md`](rules/post-process.md) | Post Processing (bloom, grade, colour correction, gamma, FXAA) | `derived` | 166 | 15 |  |  |
| [`rules/water.md`](rules/water.md) | Water: its sheets in the map, its layers, the passes that draw it, its shore, and the fog in it | `derived` | 232 | 24 | WorldWaterFog.tbl, WorldWaterLayer.tbl, WorldWaterType.tbl |  |
| [`rules/weather.md`](rules/weather.md) | Weather: the sky files' particulate models | `derived` | 49 | 3 |  |  |
| [`rules/client-side-interactions.md`](rules/client-side-interactions.md) | Client-side interactions (CSI): confirmations, key presses, taps, memory games and keypads | `derived` | 163 | 29 | ClientSideInteraction.tbl, Spell4Base.tbl | `0x0805` |
| [`rules/clouds.md`](rules/clouds.md) | Clouds: the drifting cloud models, how they are shaded, and the shadows they cast | `derived` | 122 | 12 | SkyCloudSet.tbl, SkyTrackCloudSet.tbl |  |
| [`rules/window-fade.md`](rules/window-fade.md) | Window Opacity Fades and the Auto-Fade Styles | `derived` | 102 | 15 |  |  |
| [`rules/word-filter.md`](rules/word-filter.md) | Word Filter and the Chat Profanity Filter | `derived` | 99 | 10 | WordFilter.tbl |  |

### Protocol Topic Docs (`spec/protocol/_*.md`)

| File | Topic | Lines | Opcodes Covered |
|---|---|---:|---:|
| [`protocol/_BANK.md`](protocol/_BANK.md) | Character Bank & Shared Realm Bank | 228 | 20 |
| [`protocol/_CIPHER.md`](protocol/_CIPHER.md) | WildStarFinal connection cipher | 64 | 9 |
| [`protocol/_COMBAT.md`](protocol/_COMBAT.md) | Combat: what the server must send for a fight to work and be seen | 176 | 72 |
| [`protocol/_CONTENT-FINDER.md`](protocol/_CONTENT-FINDER.md) | Content Finder: queue state and role eligibility | 109 | 22 |
| [`protocol/_GROUPS.md`](protocol/_GROUPS.md) | Groups, ready check and loot rolls: client wire messages | 507 | 73 |
| [`protocol/_ITEM-USE-ACTION-BARS.md`](protocol/_ITEM-USE-ACTION-BARS.md) | Item Use, Quest Tools, Context Spell Shortcuts & Floating Action Bars | 295 | 31 |
| [`protocol/_LEVEL-1-20-MISSING.md`](protocol/_LEVEL-1-20-MISSING.md) | Level 1-20 Missing Protocol Opcodes (Clean-Room Survey & Encounter Order) | 496 | 415 |
| [`protocol/_LOOT-ROLLS.md`](protocol/_LOOT-ROLLS.md) | Loot rolls | 70 | 12 |
| [`protocol/_MACHINERY.md`](protocol/_MACHINERY.md) | The client's message machinery (WildStar64.exe, final build 0x3EAA = 16042) | 200 | 13 |
| [`protocol/_MAIL.md`](protocol/_MAIL.md) | Mail System | 222 | 24 |
| [`protocol/_MOUNTS.md`](protocol/_MOUNTS.md) | Mount unlock, attachment and control | 68 | 19 |
| [`protocol/_QUESTING.md`](protocol/_QUESTING.md) | Questing: what a level 1-20 player's client needs, message by message | 216 | 95 |
| [`protocol/_STORE.md`](protocol/_STORE.md) | In-Game Storefront, Free Signature, `.tbl` Catalog Seeding, Currencies, & Account Inventory | 426 | 56 |
| [`protocol/_STRUCTS.md`](protocol/_STRUCTS.md) | Nested structures shared by the pilot messages | 3192 | 259 |
| [`protocol/_STS.md`](protocol/_STS.md) | STS sign-in in WildStarFinal | 113 | 1 |
| [`protocol/_TAXI.md`](protocol/_TAXI.md) | Taxis, Rapid Transport, Transmat Bind & Recall | 394 | 36 |
| [`protocol/_TRADESKILL-QUESTS.md`](protocol/_TRADESKILL-QUESTS.md) | Tradeskill Quest Objectives (Types 31, 33, and 38) & Capital Tradeskill Quests | 269 | 23 |
| [`protocol/_TRANSPORT-PING.md`](protocol/_TRANSPORT-PING.md) | Transport-level base messages: ping, pong, no-op (ids 0, 1, 2) | 72 | 7 |
| [`protocol/_VEHICLES.md`](protocol/_VEHICLES.md) | Non-Taxi Vehicles (`kind == 3`): Enter/Exit, Seats, Vehicle Bar, and Control | 414 | 26 |
| [`protocol/_WORLD-ENTRY.md`](protocol/_WORLD-ENTRY.md) | World entry: from 0x00AD to a player that stands in the world and can move | 121 | 59 |

## Specs with `[unproven]` / `unknown_` Fields

Total: **99** specified opcodes still have unproven or unknown fields.

| Opcode | Name | Dir | Status | Unknowns | Next Step |
|---|---|---|---|---:|---|
| `0x0117` | [CharacterList](protocol/0x0117-CharacterList.md) | `S2C` | `derived` | 10 | Resolve 10 unproven/unknown field(s) |
| `0x0592` | [LoginRequest](protocol/0x0592-LoginRequest.md) | `C2S` | `derived` | 10 | Resolve 10 unproven/unknown field(s) |
| `0x0003` | [ServerHello](protocol/0x0003-ServerHello.md) | `S2C` | `derived` | 8 | Resolve 8 unproven/unknown field(s) |
| `0x0262` | [RegisterWorldUnit](protocol/0x0262-RegisterWorldUnit.md) | `S2C` | `partial` | 8 | Resolve 8 unproven/unknown field(s) via FUN_1403d9760 |
| `0x015B` | [CasterResurrectedPlayer](protocol/0x015B-CasterResurrectedPlayer.md) | `S2C` | `derived` | 7 | Resolve 7 unproven/unknown field(s) via FUN_1403d90d0, FUN_1400ea3e0 |
| `0x0599` | [CharacterNameLookupResponse](protocol/0x0599-CharacterNameLookupResponse.md) | `S2C` | `derived` | 6 | Resolve 6 unproven/unknown field(s) via FUN_1403f3d30 |
| `0x07A1` | [RealmJoinRedirect](protocol/0x07A1-RealmJoinRedirect.md) | `S2C` | `derived` | 5 | Resolve 5 unproven/unknown field(s) |
| `0x023C` | [ClientEventTelemetry](protocol/0x023C-ClientEventTelemetry.md) | `C2S` | `derived` | 4 | Resolve 4 unproven/unknown field(s) via FUN_1405ef190 |
| `0x00D5` | [ClientOptionFlags](protocol/0x00D5-ClientOptionFlags.md) | `C2S` | `derived` | 3 | Resolve 3 unproven/unknown field(s) via FUN_1403b67e0 |
| `0x03DB` | [RealmRedirect](protocol/0x03DB-RealmRedirect.md) | `S2C` | `derived` | 3 | Resolve 3 unproven/unknown field(s) |
| `0x03EF` | [LoginBlob](protocol/0x03EF-LoginBlob.md) | `S2C` | `derived` | 3 | Resolve 3 unproven/unknown field(s) |
| `0x056B` | [ItemInstanceData](protocol/0x056B-ItemInstanceData.md) | `S2C` | `derived` | 3 | Resolve 3 unproven/unknown field(s) via FUN_1403b85a0 |
| `0x056C` | [ItemMultipliers](protocol/0x056C-ItemMultipliers.md) | `S2C` | `derived` | 3 | Resolve 3 unproven/unknown field(s) via FUN_1403b8540 |
| `0x08A6` | [LootItemNotice](protocol/0x08A6-LootItemNotice.md) | `S2C` | `derived` | 3 | Resolve 3 unproven/unknown field(s) via FUN_1403db1f0 |
| `0x0958` | [WarplotBattleStateUpdate](protocol/0x0958-WarplotBattleStateUpdate.md) | `S2C` | `derived` | 3 | Resolve 3 unproven/unknown field(s) via FUN_1405c16d0 |
| `0x00AD` | [WorldEntryPrepare](protocol/0x00AD-WorldEntryPrepare.md) | `S2C` | `derived` | 2 | Resolve 2 unproven/unknown field(s) via FUN_1403b6de0 |
| `0x00FC` | [BelowWorldReport](protocol/0x00FC-BelowWorldReport.md) | `C2S` | `derived` | 2 | Resolve 2 unproven/unknown field(s) via FUN_1403a25c0, FUN_140640f60 |
| `0x0110` | [GenericErrorForUnit](protocol/0x0110-GenericErrorForUnit.md) | `S2C` | `derived` | 2 | Resolve 2 unproven/unknown field(s) via FUN_1403cc530 |
| `0x01BC` | [ChatChannelJoined](protocol/0x01BC-ChatChannelJoined.md) | `S2C` | `derived` | 2 | Resolve 2 unproven/unknown field(s) via FUN_1404039f0 |
| `0x0267` | [CancelCREDDOrder](protocol/0x0267-CancelCREDDOrder.md) | `C2S` | `derived` | 2 | Resolve 2 unproven/unknown field(s) |
| `0x0437` | [GroupMemberFlagsChanged](protocol/0x0437-GroupMemberFlagsChanged.md) | `S2C` | `derived` | 2 | Resolve 2 unproven/unknown field(s) via FUN_140602d20 |
| `0x0466` | [GroupMemberStats](protocol/0x0466-GroupMemberStats.md) | `S2C` | `derived` | 2 | Resolve 2 unproven/unknown field(s) via FUN_140603380 |
| `0x04ED` | [HousingMessage04ED](protocol/0x04ED-HousingMessage04ED.md) | `C2S` | `derived` | 2 | Resolve 2 unproven/unknown field(s) |
| `0x0504` | [HousingMessage0504](protocol/0x0504-HousingMessage0504.md) | `C2S` | `derived` | 2 | Resolve 2 unproven/unknown field(s) |
| `0x058F` | [SessionAuth](protocol/0x058F-SessionAuth.md) | `C2S` | `derived` | 2 | Resolve 2 unproven/unknown field(s) |
| `0x07F2` | [LootList](protocol/0x07F2-LootList.md) | `S2C` | `derived` | 2 | Resolve 2 unproven/unknown field(s) via FUN_1403daf90 |
| `0x07F9` | [SpellFinishWithReason](protocol/0x07F9-SpellFinishWithReason.md) | `S2C` | `derived` | 2 | Resolve 2 unproven/unknown field(s) via FUN_1405a5550 |
| `0x07FF` | [SpellStart](protocol/0x07FF-SpellStart.md) | `S2C` | `derived` | 2 | Resolve 2 unproven/unknown field(s) via FUN_1405a51a0 |
| `0x0889` | [UnitDisplayFlags](protocol/0x0889-UnitDisplayFlags.md) | `S2C` | `derived` | 2 | Resolve 2 unproven/unknown field(s) via FUN_1403dede0 |
| `0x088C` | [UnitDeathState](protocol/0x088C-UnitDeathState.md) | `S2C` | `derived` | 2 | Resolve 2 unproven/unknown field(s) via FUN_1403db870 |
| `0x0905` | [UnitModelUpdate](protocol/0x0905-UnitModelUpdate.md) | `S2C` | `derived` | 2 | Resolve 2 unproven/unknown field(s) via FUN_1403dbb70 |
| `0x0975` | [AccountItemAdd](protocol/0x0975-AccountItemAdd.md) | `S2C` | `derived` | 2 | Resolve 2 unproven/unknown field(s) |
| `0x009A` | [CastAbilitySlot](protocol/0x009A-CastAbilitySlot.md) | `C2S` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_14039a040 |
| `0x00DC` | [CharacterCreateResult](protocol/0x00DC-CharacterCreateResult.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) |
| `0x010E` | [HousingIdentifiers](protocol/0x010E-HousingIdentifiers.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1403cd6d0 |
| `0x0116` | [CreateOptionList](protocol/0x0116-CreateOptionList.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) |
| `0x011C` | [LootBindCheck](protocol/0x011C-LootBindCheck.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_14039cee0 |
| `0x014C` | [VendorRepair](protocol/0x014C-VendorRepair.md) | `C2S` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1403c28f0, FUN_1403c2a20 |
| `0x019B` | [AssignLocalPlayer](protocol/0x019B-AssignLocalPlayer.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1403b5ad0 |
| `0x01AB` | [ResurrectOptions](protocol/0x01AB-ResurrectOptions.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_140425910 |
| `0x01BB` | [ChatChannelJoinResult](protocol/0x01BB-ChatChannelJoinResult.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1400ea3e0 |
| `0x01C0` | [ChatChannelMemberList](protocol/0x01C0-ChatChannelMemberList.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_140403d70 |
| `0x0355` | [UnitDestroy](protocol/0x0355-UnitDestroy.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1403d98f0 |
| `0x0261` | [UnitVisualEffects](protocol/0x0261-UnitVisualEffects.md) | `S2C` | `verified` | 1 | Resolve 1 unproven/unknown field(s) |
| `0x0264` | [UnitVisualGroup](protocol/0x0264-UnitVisualGroup.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) |
| `0x0357` | [DialogStart](protocol/0x0357-DialogStart.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_140554510 |
| `0x0358` | [DialogEnd](protocol/0x0358-DialogEnd.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_14050f770 |
| `0x0362` | [QuestPeriodicReset](protocol/0x0362-QuestPeriodicReset.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_140611e30 |
| `0x037E` | [Emote](protocol/0x037E-Emote.md) | `C2S` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1403a2550, FUN_140405e90 |
| `0x038C` | [WorldEnvelope](protocol/0x038C-WorldEnvelope.md) | `C2S` | `derived` | 1 | Resolve 1 unproven/unknown field(s) |
| `0x039F` | [FriendshipAccountInvitesSnapshot](protocol/0x039F-FriendshipAccountInvitesSnapshot.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1405e1c10 |
| `0x0405` | [GroupMemberAdded](protocol/0x0405-GroupMemberAdded.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1406026e0 |
| `0x0410` | [GroupFlagsChanged](protocol/0x0410-GroupFlagsChanged.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_140602ca0 |
| `0x0414` | [GroupInstanceDifficultyChanged](protocol/0x0414-GroupInstanceDifficultyChanged.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1400a8020 |
| `0x042F` | [GroupLootRulesChanged](protocol/0x042F-GroupLootRulesChanged.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_140603560 |
| `0x0436` | [GroupMemberMatchPenalties](protocol/0x0436-GroupMemberMatchPenalties.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1406029b0 |
| `0x0447` | [GroupLeaderChanged](protocol/0x0447-GroupLeaderChanged.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1406031d0 |
| `0x0450` | [GroupMemberRemoved](protocol/0x0450-GroupMemberRemoved.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1406027e0 |
| `0x0462` | [GroupMaxSizeChanged](protocol/0x0462-GroupMaxSizeChanged.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_140602c30 |
| `0x0469` | [GroupMemberPositions](protocol/0x0469-GroupMemberPositions.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_140426bc0 |
| `0x0506` | [HousingNeighborhoodRecords](protocol/0x0506-HousingNeighborhoodRecords.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1404ba4f0 |
| `0x0510` | [UpdateHousingPlug](protocol/0x0510-UpdateHousingPlug.md) | `C2S` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1404b73e0, FUN_1404b7540 |
| `0x0522` | [HousingMessage0522](protocol/0x0522-HousingMessage0522.md) | `C2S` | `derived` | 1 | Resolve 1 unproven/unknown field(s) |
| `0x0523` | [HousingMessage0523](protocol/0x0523-HousingMessage0523.md) | `C2S` | `derived` | 1 | Resolve 1 unproven/unknown field(s) |
| `0x0531` | [VisitHousingResidence](protocol/0x0531-VisitHousingResidence.md) | `C2S` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_14070f470, FUN_140736180 |
| `0x0567` | [ItemFlags](protocol/0x0567-ItemFlags.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1403acbb0 |
| `0x056A` | [ItemOperationError](protocol/0x056A-ItemOperationError.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1403b7770 |
| `0x056D` | [ItemSlotValues](protocol/0x056D-ItemSlotValues.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1403acbb0, FUN_14056aba0 |
| `0x0591` | [LoginFlag](protocol/0x0591-LoginFlag.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) |
| `0x05DC` | [MatchLeft](protocol/0x05DC-MatchLeft.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1405c1850 |
| `0x0640` | [DisabledGameplaySystems](protocol/0x0640-DisabledGameplaySystems.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1403cd760 |
| `0x066C` | [PathMessage066C](protocol/0x066C-PathMessage066C.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_140432a10, FUN_14034bdd0 |
| `0x0673` | [PathMessage0673](protocol/0x0673-PathMessage0673.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_140335f10, FUN_14018ee90 |
| `0x0675` | [PathMessage0675](protocol/0x0675-PathMessage0675.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_140335f10, FUN_14018ee90 |
| `0x06BF` | [PathCurrentEpisode](protocol/0x06BF-PathCurrentEpisode.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_14056ea80 |
| `0x0755` | [UnitDialogBlocked](protocol/0x0755-UnitDialogBlocked.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_140641640 |
| `0x0761` | [RealmList](protocol/0x0761-RealmList.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) |
| `0x07F4` | [SpellGo](protocol/0x07F4-SpellGo.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_140561c30, FUN_8] |
| `0x07FA` | [SpellFailed](protocol/0x07FA-SpellFailed.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1405a56b0 |
| `0x0801` | [CancelCast](protocol/0x0801-CancelCast.md) | `C2S` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_14039cc30, FUN_14039cce0 |
| `0x080E` | [SpellCooldownsCleared](protocol/0x080E-SpellCooldownsCleared.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_14046b440 |
| `0x080F` | [SpellTargetDurationReset](protocol/0x080F-SpellTargetDurationReset.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1405a5a10 |
| `0x0845` | [ServerTimeOfDay](protocol/0x0845-ServerTimeOfDay.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via 0x1403ec841 |
| `0x0853` | [CraftState0853](protocol/0x0853-CraftState0853.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1405e6690 |
| `0x0854` | [CraftState0854](protocol/0x0854-CraftState0854.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1405e6830 |
| `0x0860` | [TradeskillRecord](protocol/0x0860-TradeskillRecord.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1405e52f0 |
| `0x0879` | [UnitAware](protocol/0x0879-UnitAware.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1403dc300 |
| `0x0880` | [UnitCCStateRemove](protocol/0x0880-UnitCCStateRemove.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1403d90d0, FUN_14045d9c0 |
| `0x0897` | [UnitEvaded](protocol/0x0897-UnitEvaded.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1403db920 |
| `0x08A2` | [LootRollChoiceNotice](protocol/0x08A2-LootRollChoiceNotice.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1403db510 |
| `0x08A3` | [LootRollResult](protocol/0x08A3-LootRollResult.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1403db610 |
| `0x0919` | [PlayerCounterUpdate](protocol/0x0919-PlayerCounterUpdate.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1403c70e0 |
| `0x092F` | [PlayerHealth](protocol/0x092F-PlayerHealth.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) via FUN_1403da0b0 |
| `0x0976` | [AccountPendingItemAdd](protocol/0x0976-AccountPendingItemAdd.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) |
| `0x097D` | [AccountPendingItemGroupRemove](protocol/0x097D-AccountPendingItemGroupRemove.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) |
| `0x097E` | [AccountPendingItemRemove](protocol/0x097E-AccountPendingItemRemove.md) | `S2C` | `derived` | 1 | Resolve 1 unproven/unknown field(s) |
| `0x096E` | [DailyLoginRewardState](protocol/0x096E-DailyLoginRewardState.md) | `S2C` | `derived` | 2 | Resolve 2 unproven/unknown field(s) |
| `0x045C` | [GroupSetMemberOrder](protocol/0x045C-GroupSetMemberOrder.md) | `C2S` | `derived` | 1 | Verify against a real-client capture |

## Unspecified Opcodes Roadmap

### A. With a Known World Handler, Sender or Lua Binding (64)

The easiest to specify next: the client's world dispatcher case, sender call site and/or Lua API name is already known.

| Opcode | Dir | Size | Read / Write | World Handler(s) | World Sender(s) | Lua Bindings |
|---|---|---:|---|---|---|---|
| `0x0072` | `C2S` | 24 | `FUN_14008be20` | - | `FUN_140523a60` | - |
| `0x0091` | `S2C` | 8 | `FUN_140081eb0` | `FUN_14062d0f0` | - | - |
| `0x00B7` | `S2C` | 1 | `FUN_14007d8e0` | `FUN_1403c9a70` | - | - |
| `0x00C2` | `C2S` | 8 | `FUN_140089570` | - | `FUN_1403994f0` | - |
| `0x00DF` | `S2C` | 1 | `FUN_14007d8e0` | `FUN_140008410`, `FUN_1400ea3e0` | - | - |
| `0x0101` | `S2C` | 1 | `FUN_14007d8e0` | `FUN_1400ea3e0` | - | - |
| `0x010D` | `S2C` | 1 | `FUN_14007d8e0` | `FUN_1403c9970` | - | - |
| `0x0143` | `S2C` | 1 | `FUN_14007d8e0` | `FUN_1403cbc80` | - | - |
| `0x0145` | `S2C` | 4 | `FUN_14007fdc0` | `FUN_1400ea3e0` | - | - |
| `0x0150` | `C2S` | 1 | `FUN_140001ba0` | - | `FUN_1406fed20` | `ResetAttributePoints(0)` |
| `0x0157` | `S2C` | 8 | `FUN_14008e030` | `FUN_c8]` | - | - |
| `0x0160` | `S2C` | 1 | `FUN_14007d8e0` | `FUN_1400ea3e0` | - | - |
| `0x017C` | `C2S` | 24 | `FUN_14008acc0` | - | `FUN_1406febf0` | `SpendAttributePoints(0)` |
| `0x019C` | `S2C` | 16 | `FUN_14008e1f0` | `FUN_1403d1c00` | - | - |
| `0x01A6` | `S2C` | 4 | `FUN_140080c60` | `FUN_1400ea3e0` | - | - |
| `0x01A8` | `S2C` | 16 | `FUN_14008de20` | `FUN_1403acbb0` | - | - |
| `0x01EF` | `S2C` | 16 | `FUN_1400a0890` | `FUN_1405ef270` | - | - |
| `0x025F` | `S2C` | 44 | `FUN_140095c20` | `FUN_140600e10` | - | - |
| `0x0260` | `S2C` | 16 | `FUN_140095ce0` | `FUN_140600e10` | - | - |
| `0x026A` | `S2C` | 80 | `FUN_14009ff80` | `FUN_14042b9a0` | - | - |
| `0x026B` | `C2S` | 32 | `FUN_14009fb50` | - | `FUN_1405194b0` | - |
| `0x034E` | `S2C` | 40 | `FUN_1400a4260` | `FUN_1406424a0` | - | - |
| `0x034F` | `S2C` | 8 | `FUN_1400a3f70` | `FUN_140780790` | - | - |
| `0x0350` | `S2C` | 4 | `FUN_14007ab50` | `FUN_140780a00` | - | - |
| `0x0351` | `S2C` | 32 | `FUN_1400a3fd0` | `FUN_140642430` | - | - |
| `0x0366` | `S2C` | 12 | `FUN_1400a0aa0` | `FUN_1403aa8e0` | - | - |
| `0x036F` | `S2C` | 8 | `FUN_14007c340` | `FUN_14043f470`, `FUN_14043f330`, `FUN_1405f9e30` | - | - |
| `0x0431` | `S2C` | 24 | `FUN_140084740` | `FUN_140607310` | - | - |
| `0x0438` | `S2C` | 40 | `FUN_140083990` | `FUN_140602ed0` | - | - |
| `0x043A` | `S2C` | 8 | `FUN_14007c340` | `FUN_1403cc420` | - | - |
| `0x0441` | `S2C` | 56 | `FUN_140083c60` | `FUN_140603a60` | - | - |
| `0x0459` | `C2S` | 32 | `FUN_140084f80` | - | `FUN_1406bfa00` | - |
| `0x045A` | `S2C` | 32 | `FUN_140085060` | `FUN_1403d9500`, `FUN_1400ea3e0` | - | - |
| `0x04DA` | `S2C` | 24 | `FUN_14008ff20` | `FUN_1403aa630` | - | - |
| `0x0554` | `S2C` | 4 | `FUN_14007ab50` | `FUN_1403f3f10` | - | - |
| `0x059C` | `C2S` | 4 | `FUN_14007a610` | - | `FUN_1403f87b0`, `FUN_1403f8940` | `RequestRealmName(1)` |
| `0x059D` | `S2C` | 16 | `FUN_14007a6c0` | `FUN_1403f3e60` | - | - |
| `0x05A0` | `S2C` | 8 | `FUN_14008da10` | `FUN_1403ac780`, `FUN_1400ea3e0` | - | - |
| `0x05A1` | `S2C` | 16 | `FUN_140080b00` | `FUN_1405fea40` | - | - |
| `0x063F` | `S2C` | 4 | `FUN_1400807f0` | `FUN_1403cba60` | - | - |
| `0x0723` | `S2C` | 4 | `FUN_14007ab50` | `FUN_14034bdd0`, `FUN_1400ea3e0` | - | - |
| `0x0724` | `S2C` | 8 | `FUN_140080d20` | `FUN_1400ea3e0` | - | - |
| `0x074A` | `S2C` | 24 | `FUN_140080c80` | `FUN_1403d90d0`, `FUN_14046c8e0` | - | - |
| `0x0767` | `S2C` | 16 | `FUN_140092d40` | `FUN_1405828f0` | - | - |
| `0x0768` | `S2C` | 32 | `FUN_140092cd0` | `FUN_1405827f0` | - | - |
| `0x0769` | `S2C` | 24 | `FUN_140091ef0` | `FUN_1405845f0`, `FUN_14057e580` | - | - |
| `0x076A` | `S2C` | 48 | `FUN_140092f80` | `FUN_1405838b0` | - | - |
| `0x076B` | `S2C` | 16 | `FUN_140092ec0` | `FUN_1405834d0` | - | - |
| `0x076C` | `S2C` | 24 | `FUN_140086e70` | `FUN_140582850` | - | - |
| `0x076D` | `S2C` | 16 | `FUN_140092e00` | `FUN_140582fa0` | - | - |
| `0x076E` | `C2S` | 16 | `FUN_1400867f0` | - | `FUN_140584840` | - |
| `0x076F` | `C2S` | 4 | `FUN_14007e610` | - | `FUN_1405847a0`, `FUN_14075dab0`, `FUN_14075db20` | `RecruitmentSubscribe(0)`, `RecruitmentUnsubscribe(0)` |
| `0x077D` | `S2C` | 4 | `FUN_14007ab50` | `FUN_1406011c0` | - | - |
| `0x078C` | `S2C` | 16 | `FUN_14007fef0` | `FUN_1403f42e0` | - | - |
| `0x07B6` | `C2S` | 32 | `FUN_140080220` | - | `FUN_1403f42e0` | - |
| `0x07D0` | `S2C` | 4 | `FUN_14007a530` | `FUN_1404d1a40` | - | - |
| `0x0832` | `S2C` | 4 | `FUN_14007ab50` | `FUN_1403cd550` | - | - |
| `0x0892` | `S2C` | 4 | `FUN_14007ab50` | `FUN_1403d90d0` | - | - |
| `0x08A8` | `S2C` | 20 | `FUN_140098460` | `FUN_1403dc010` | - | - |
| `0x08CC` | `S2C` | 16 | `FUN_1400980f0` | `FUN_1403d90d0`, `FUN_14045b030` | - | - |
| `0x08D3` | `S2C` | 8 | `FUN_14007ad00` | `FUN_1403d90d0`, `FUN_1401f64e0` | - | - |
| `0x08F6` | `S2C` | 8 | `FUN_14007a040` | `FUN_1403d90d0` | - | - |
| `0x0932` | `S2C` | 8 | `FUN_14007a040` | `FUN_1403d90d0`, `FUN_14045ad90` | - | - |
| `0x0939` | `S2C` | 24 | `FUN_140097ee0` | `FUN_1403d90d0`, `FUN_1404835c0`, `FUN_14034bdd0`, `FUN_14045b030`, `FUN_14045b790` | - | - |

### B. Other Registered Opcodes (95)

Pregame/login/auxiliary opcodes with no world-dispatch or world-sender match; each has its codec entry points from the registry.

| Opcode | Dir | Size | Size Fn | Write Fn | Read Fn | Next Step |
|---|---|---:|---|---|---|---|
| `0x0000` | `UNKNOWN` | 0 | - | - | - | Decompile struct_size=0 |
| `0x0001` | `UNKNOWN` | 0 | - | - | - | Decompile struct_size=0 |
| `0x0002` | `UNKNOWN` | 0 | - | - | - | Decompile struct_size=0 |
| `0x0015` | `S2C` | 8 | - | - | `FUN_140081f00` | Decompile read=FUN_140081f00 |
| `0x003D` | `BOTH` | 24 | `FUN_1400aba20` | `FUN_1400aba70` | `FUN_1400abc00` | Decompile read=FUN_1400abc00, write=FUN_1400aba70, size=FUN_1400aba20 |
| `0x00B9` | `C2S` | 4 | `FUN_14007d000` | `FUN_14007d010` | - | Decompile write=FUN_14007d010, size=FUN_14007d000 |
| `0x00C8` | `C2S` | 4 | `FUN_14008a140` | `FUN_14008a150` | - | Decompile write=FUN_14008a150, size=FUN_14008a140 |
| `0x00CB` | `S2C` | 1 | - | - | `FUN_14007d8e0` | Decompile read=FUN_14007d8e0 |
| `0x00CC` | `S2C` | 4 | - | - | `FUN_14007c3a0` | Decompile read=FUN_14007c3a0 |
| `0x00CD` | `S2C` | 4 | - | - | `FUN_14007c3a0` | Decompile read=FUN_14007c3a0 |
| `0x00CE` | `S2C` | 8 | - | - | `FUN_140080d20` | Decompile read=FUN_140080d20 |
| `0x00D1` | `S2C` | 1 | - | - | `FUN_14007d8e0` | Decompile read=FUN_14007d8e0 |
| `0x00DA` | `C2S` | 8 | `FUN_14007d830` | `FUN_14007ec70` | - | Decompile write=FUN_14007ec70, size=FUN_14007d830 |
| `0x00ED` | `C2S` | 32 | `FUN_1400a61e0` | `FUN_1400a6200` | - | Decompile write=FUN_1400a6200, size=FUN_1400a61e0 |
| `0x00FD` | `C2S` | 1 | `FUN_140001b70` | `FUN_140001ba0` | - | Decompile write=FUN_140001ba0, size=FUN_140001b70 |
| `0x010F` | `S2C` | 160 | - | - | `FUN_14007f720` | Decompile read=FUN_14007f720 |
| `0x011B` | `C2S` | 1 | `FUN_140001b70` | `FUN_140001ba0` | - | Decompile write=FUN_140001ba0, size=FUN_140001b70 |
| `0x011D` | `C2S` | 4 | `FUN_14007d000` | `FUN_14007d010` | - | Decompile write=FUN_14007d010, size=FUN_14007d000 |
| `0x012D` | `C2S` | 8 | `FUN_14007ae30` | `FUN_14007ae80` | - | Decompile write=FUN_14007ae80, size=FUN_14007ae30 |
| `0x0139` | `S2C` | 16 | - | - | `FUN_14007b930` | Decompile read=FUN_14007b930 |
| `0x016E` | `S2C` | 4 | - | - | `FUN_14007ab50` | Decompile read=FUN_14007ab50 |
| `0x0181` | `S2C` | 4 | - | - | `FUN_14007ab50` | Decompile read=FUN_14007ab50 |
| `0x019A` | `S2C` | 8 | - | - | `FUN_14007fcf0` | Decompile read=FUN_14007fcf0 |
| `0x019E` | `S2C` | 4 | - | - | `FUN_14007ab50` | Decompile read=FUN_14007ab50 |
| `0x01A9` | `S2C` | 8 | - | - | `FUN_14008d430` | Decompile read=FUN_14008d430 |
| `0x01B6` | `BOTH` | 16 | `FUN_140085160` | `FUN_140085170` | `FUN_1400852f0` | Decompile read=FUN_1400852f0, write=FUN_140085170, size=FUN_140085160 |
| `0x01B8` | `BOTH` | 104 | `FUN_140085ac0` | `FUN_140085af0` | `FUN_140085ca0` | Decompile read=FUN_140085ca0, write=FUN_140085af0, size=FUN_140085ac0 |
| `0x01C1` | `BOTH` | 32 | `FUN_1400860c0` | `FUN_1400861b0` | `FUN_140086410` | Decompile read=FUN_140086410, write=FUN_1400861b0, size=FUN_1400860c0 |
| `0x01C4` | `BOTH` | 32 | `FUN_140085d40` | `FUN_140085e30` | `FUN_140085fe0` | Decompile read=FUN_140085fe0, write=FUN_140085e30, size=FUN_140085d40 |
| `0x0253` | `C2S` | 16 | `FUN_14007e420` | `FUN_14007e4b0` | - | Decompile write=FUN_14007e4b0, size=FUN_14007e420 |
| `0x0265` | `C2S` | 16 | `FUN_140082c00` | `FUN_140082c10` | - | Decompile write=FUN_140082c10, size=FUN_140082c00 |
| `0x0347` | `S2C` | 16 | - | - | `FUN_1400980f0` | Decompile read=FUN_1400980f0 |
| `0x0348` | `S2C` | 48 | - | - | `FUN_1400a40c0` | Decompile read=FUN_1400a40c0 |
| `0x0349` | `S2C` | 1 | - | - | `FUN_14007d8e0` | Decompile read=FUN_14007d8e0 |
| `0x034A` | `S2C` | 4 | - | - | `FUN_14007ab50` | Decompile read=FUN_14007ab50 |
| `0x034B` | `S2C` | 1 | - | - | `FUN_14007d8e0` | Decompile read=FUN_14007d8e0 |
| `0x034C` | `S2C` | 28 | - | - | `FUN_1400a4040` | Decompile read=FUN_1400a4040 |
| `0x034D` | `S2C` | 64 | - | - | `FUN_1400a4150` | Decompile read=FUN_1400a4150 |
| `0x038F` | `BOTH` | 40 | `FUN_1400a3630` | `FUN_1400a3640` | `FUN_1400a3700` | Decompile read=FUN_1400a3700, write=FUN_1400a3640, size=FUN_1400a3630 |
| `0x03E8` | `C2S` | 1 | `FUN_140001b70` | `FUN_140001ba0` | - | Decompile write=FUN_140001ba0, size=FUN_140001b70 |
| `0x03F0` | `C2S` | 1 | `FUN_140001b70` | `FUN_140001ba0` | - | Decompile write=FUN_140001ba0, size=FUN_140001b70 |
| `0x0460` | `C2S` | 16 | `FUN_140084d40` | `FUN_140084d50` | - | Decompile write=FUN_140084d50, size=FUN_140084d40 |
| `0x0550` | `BOTH` | 4 | `FUN_14007d000` | `FUN_14007d010` | `FUN_14007ab50` | Decompile read=FUN_14007ab50, write=FUN_14007d010, size=FUN_14007d000 |
| `0x0551` | `S2C` | 16 | - | - | `FUN_140096060` | Decompile read=FUN_140096060 |
| `0x056E` | `C2S` | 1 | `FUN_140001b70` | `FUN_140001ba0` | - | Decompile write=FUN_140001ba0, size=FUN_140001b70 |
| `0x057B` | `C2S` | 1 | `FUN_140001b70` | `FUN_140001ba0` | - | Decompile write=FUN_140001ba0, size=FUN_140001b70 |
| `0x058C` | `S2C` | 8 | - | - | `FUN_140080d20` | Decompile read=FUN_140080d20 |
| `0x05CF` | `S2C` | 4 | - | - | `FUN_140099110` | Decompile read=FUN_140099110 |
| `0x062A` | `BOTH` | 4 | `FUN_14007d000` | `FUN_14007d010` | `FUN_14007ab50` | Decompile read=FUN_14007ab50, write=FUN_14007d010, size=FUN_14007d000 |
| `0x063E` | `BOTH` | 8 | `FUN_14007ae30` | `FUN_14007ae80` | `FUN_140080d20` | Decompile read=FUN_140080d20, write=FUN_14007ae80, size=FUN_14007ae30 |
| `0x06DE` | `S2C` | 4 | - | - | `FUN_1400807f0` | Decompile read=FUN_1400807f0 |
| `0x06F7` | `S2C` | 8 | - | - | `FUN_14007c0c0` | Decompile read=FUN_14007c0c0 |
| `0x06FB` | `S2C` | 8 | - | - | `FUN_14007a040` | Decompile read=FUN_14007a040 |
| `0x0701` | `C2S` | 8 | `FUN_1400a69c0` | `FUN_1400a69d0` | - | Decompile write=FUN_1400a69d0, size=FUN_1400a69c0 |
| `0x0718` | `S2C` | 32 | - | - | `FUN_14008bf80` | Decompile read=FUN_14008bf80 |
| `0x0760` | `BOTH` | 88 | `FUN_1400abc90` | `FUN_1400abd30` | `FUN_1400ac130` | Decompile read=FUN_1400ac130, write=FUN_1400abd30, size=FUN_1400abc90 |
| `0x0762` | `BOTH` | 16 | `FUN_1400ac3a0` | `FUN_1400ac410` | `FUN_1400ac590` | Decompile read=FUN_1400ac590, write=FUN_1400ac410, size=FUN_1400ac3a0 |
| `0x0775` | `S2C` | 8 | - | - | `FUN_140079f70` | Decompile read=FUN_140079f70 |
| `0x078F` | `C2S` | 1 | `FUN_140001b70` | `FUN_140001ba0` | - | Decompile write=FUN_140001ba0, size=FUN_140001b70 |
| `0x0795` | `C2S` | 1016 | `FUN_14007df70` | `FUN_14007e070` | - | Decompile write=FUN_14007e070, size=FUN_14007df70 |
| `0x079E` | `C2S` | 1 | `FUN_140001b70` | `FUN_140001ba0` | - | Decompile write=FUN_140001ba0, size=FUN_140001b70 |
| `0x07DB` | `S2C` | 4 | - | - | `FUN_14007ab50` | Decompile read=FUN_14007ab50 |
| `0x07E3` | `BOTH` | 4 | `FUN_14007d000` | `FUN_14007d010` | `FUN_14007ab50` | Decompile read=FUN_14007ab50, write=FUN_14007d010, size=FUN_14007d000 |
| `0x07E4` | `S2C` | 1 | - | - | `FUN_14007d8e0` | Decompile read=FUN_14007d8e0 |
| `0x0846` | `S2C` | 4 | - | - | `FUN_140080c60` | Decompile read=FUN_140080c60 |
| `0x084B` | `S2C` | 24 | - | - | `FUN_1400a3af0` | Decompile read=FUN_1400a3af0 |
| `0x0855` | `S2C` | 12 | - | - | `FUN_140081df0` | Decompile read=FUN_140081df0 |
| `0x0865` | `C2S` | 8 | `FUN_14007d830` | `FUN_14007d840` | - | Decompile write=FUN_14007d840, size=FUN_14007d830 |
| `0x08A0` | `S2C` | 72 | - | - | `FUN_1400a4920` | Decompile read=FUN_1400a4920 |
| `0x08A4` | `S2C` | 8 | - | - | `FUN_14007a040` | Decompile read=FUN_14007a040 |
| `0x0928` | `BOTH` | 8 | `FUN_140089240` | `FUN_1400898b0` | `FUN_14008ce80` | Decompile read=FUN_14008ce80, write=FUN_1400898b0, size=FUN_140089240 |
| `0x0942` | `C2S` | 4 | `FUN_1400a6b50` | `FUN_1400a6b60` | - | Decompile write=FUN_1400a6b60, size=FUN_1400a6b50 |
| `0x096A` | `S2C` | 48 | - | - | `FUN_1400a0300` | Decompile read=FUN_1400a0300 |
| `0x096B` | `S2C` | 16 | - | - | `FUN_1400a0350` | Decompile read=FUN_1400a0350 |
| `0x096C` | `S2C` | 16 | - | - | `FUN_140098280` | Decompile read=FUN_140098280 |
| `0x096F` | `S2C` | 4 | - | - | `FUN_14007ab50` | Decompile read=FUN_14007ab50 |
| `0x0978` | `S2C` | 16 | - | - | `FUN_1400a0160` | Decompile read=FUN_1400a0160 |
| `0x097A` | `S2C` | 16 | - | - | `FUN_1400a0210` | Decompile read=FUN_1400a0210 |
| `0x097B` | `S2C` | 4 | - | - | `FUN_1400804e0` | Decompile read=FUN_1400804e0 |
| `0x0986` | `S2C` | 8 | - | - | `FUN_1400806f0` | Decompile read=FUN_1400806f0 |
| `0x098F` | `S2C` | 32 | - | - | `FUN_1400a1230` | Decompile read=FUN_1400a1230 |
| `0x10000` | `S2C` | 1 | - | - | `FUN_14007d8e0` | Decompile read=FUN_14007d8e0 |
| `0x10100` | `S2C` | 1 | - | - | `FUN_14007d8e0` | Decompile read=FUN_14007d8e0 |
| `0x10101` | `S2C` | 18 | - | - | `FUN_1400a21f0` | Decompile read=FUN_1400a21f0 |
| `0x10102` | `S2C` | 128 | - | - | `FUN_1400a22d0` | Decompile read=FUN_1400a22d0 |
| `0x10103` | `S2C` | 52 | - | - | `FUN_1400a28b0` | Decompile read=FUN_1400a28b0 |
| `0x10201` | `S2C` | 38 | - | - | `FUN_1400a2250` | Decompile read=FUN_1400a2250 |
| `0x10202` | `S2C` | 68 | - | - | `FUN_1400a23b0` | Decompile read=FUN_1400a23b0 |
| `0x10302` | `S2C` | 180 | - | - | `FUN_1400a2450` | Decompile read=FUN_1400a2450 |
| `0x10303` | `S2C` | 128 | - | - | `FUN_1400a2600` | Decompile read=FUN_1400a2600 |
| `0x10402` | `S2C` | 68 | - | - | `FUN_1400a2550` | Decompile read=FUN_1400a2550 |
| `0x10403` | `S2C` | 136 | - | - | `FUN_1400a2740` | Decompile read=FUN_1400a2740 |
| `0x30101` | `S2C` | 176 | - | - | `FUN_1400a6ca0` | Decompile read=FUN_1400a6ca0 |
| `0x30201` | `S2C` | 72 | - | - | `FUN_1400a6ec0` | Decompile read=FUN_1400a6ec0 |
