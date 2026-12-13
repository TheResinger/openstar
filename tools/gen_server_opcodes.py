"""Generate SERVER_OPCODES_TODO.md from a bezgelor server checkout.

Usage:
    python tools/gen_server_opcodes.py <path-to-bezgelor-repo> SERVER_OPCODES_TODO.md

Parses the server's handler registrations (packet_registry.ex default_handlers +
every {:client_*, Handler} tuple across apps/, e.g. handler_registration.ex) and
resolves each to its opcode via opcode/table.ex + opcode.ex (@extra, @aliases).
The set of already-implemented opcodes lives in the `done`/`partial` sets below;
update them as Openstar's client gains features.
"""

import re, sys, os

REPO = sys.argv[1]
OUT = sys.argv[2]

def read(p):
    with open(p, encoding="utf-8") as f:
        return f.read()

table = read(P := os.path.join(REPO, "apps/bezgelor_protocol/lib/bezgelor_protocol/opcode/table.ex"))
opcode_ex = read(os.path.join(REPO, "apps/bezgelor_protocol/lib/bezgelor_protocol/opcode.ex"))

entry_re = re.compile(r'\{:([a-z0-9_]+),\s*(0x[0-9A-Fa-f]+),\s*"([^"]+)"\}')
value, name = {}, {}
for txt in (table, opcode_ex):
    for m in entry_re.finditer(txt):
        a, v, n = m.group(1), int(m.group(2), 16), m.group(3)
        value[a] = v; name[a] = n

alias = {}
am = re.search(r'@aliases\s*%\{(.*?)\}', opcode_ex, re.S)
if am:
    for m in re.finditer(r'([a-z0-9_]+):\s*:([a-z0-9_]+)', am.group(1)):
        alias[m.group(1)] = m.group(2)
canon = lambda a: alias.get(a, a)

reg_re = re.compile(r'\{:((?:client_|bi_)[a-z0-9_]+),\s*([A-Za-z0-9_.]+)\}')
map_re = re.compile(r'^\s*((?:client_|bi_)[a-z0-9_]+):\s*([A-Za-z][A-Za-z0-9_.]*Handler[A-Za-z0-9_.]*|Handler\.[A-Za-z0-9_.]+)', re.M)
atoms, handler_of = set(), {}
for root, _, files in os.walk(os.path.join(REPO, "apps")):
    for fn in files:
        if not fn.endswith(".ex"): continue
        txt = read(os.path.join(root, fn))
        for m in reg_re.finditer(txt):
            atoms.add(m.group(1)); handler_of.setdefault(m.group(1), m.group(2))
        for m in map_re.finditer(txt):
            atoms.add(m.group(1)); handler_of.setdefault(m.group(1), m.group(2))

def resolve(a):
    c = canon(a); return value.get(c), name.get(c, a)

# keep only atoms that resolve to a real opcode value
rows = []
for a in atoms:
    v, n = resolve(a)
    if v is None:  # regex false positive (struct field, etc.)
        continue
    rows.append((v, n, a, handler_of.get(a, "")))

# implemented client->server opcodes in Openstar (by value)
done = {0x0592, 0x058F, 0x0244, 0x07E0, 0x07DD, 0x00F2,
        0x0635,  # movement control ack (net acks every ServerMovementControl)
        0x0637}  # ClientEntityCommand (headless client: SetPosition/SetRotation)
partial = {0x0000,  # client_state: Openstar sends 0x0000 as an in-world keepalive
           0x01C3}  # ClientChat: Say lines without item/quest link formats

# category rules: (title, predicate on canonical atom name)
def cat(a):
    s = canon(a)
    rules = [
        ("Session & handshake", lambda s: s in {
            "client_state","client_hello_auth_realm","client_hello_realm","client_encrypted",
            "client_packed","client_packed_world","client_pregame_keep_alive","client_entered_world",
            "client_realm_list","client_realm_select","client_played_request","client_logout_request",
            "client_logout_confirm","client_player_info_request","client_realm_info_request"} or s=="client_hello_auth"),
        ("Character management", lambda s: s.startswith("client_character_")),
        ("Telemetry & reporting", lambda s: s.startswith("client_statistics_") or s in {"client_incident_report","client_report_bug","client_stuck"}),
        ("Keybindings", lambda s: "input_key_set" in s),
        ("Movement, entity & world state", lambda s: s in {
            "client_entity_command","client_zone_change","client_player_movement_speed_update",
            "client_entity_select","client_entity_interact","client_entity_interact_chair",
            "client_dash","client_set_sprint_state","client_cc_state_knockdown_break",
            "client_unknown_0x0635","client_cinematic_state","client_dialog_opened"}),
        ("Spells & combat", lambda s: ("cast" in s and "forecast" not in s) or s in {
            "client_spell_stop_cast","client_cancel_effect","client_spell_client_side_interaction",
            "client_activate_unit","client_activate_unit_cast","client_resurrect_accept",
            "client_resurrect_request","client_random_roll_request","client_combat_options",
            "client_combat_log_disable_others","client_combat_log_disables"}),
        ("Specs, AMPs & action sets", lambda s: "action_set_changes" in s or s in {
            "client_set_spec","client_set_stance","client_commit_amp_spec","client_respec_amps"}),
        ("Items & inventory", lambda s: s.startswith("client_item_") or s=="client_repair_items"),
        ("Vendors", lambda s: "vendor" in s or s=="client_buyback_item_from_vendor"),
        ("Loot", lambda s: s.startswith("client_loot_")),
        ("Mail", lambda s: s.startswith("client_mail_")),
        ("Quests & dialog", lambda s: s.startswith("client_quest_") or s=="client_communicator_action"),
        ("Paths (Explorer/Scientist/Settler/Soldier)", lambda s: s.startswith("client_path_")),
        ("Pets & vanity pets", lambda s: s.startswith("client_pet_") or s=="client_summon_vanity_pet"),
        ("Costumes", lambda s: s.startswith("client_costume_")),
        ("Chat & social", lambda s: s.startswith("client_chat") or s.startswith("client_ic_comm_") or "emote" in s or s in {"client_who_request","client_inspect_player_request"}),
        ("Friends", lambda s: s.startswith("client_friendship_")),
        ("Groups / parties", lambda s: s.startswith("client_group_")),
        ("Guilds", lambda s: s.startswith("client_guild_") or s in {"client_war_party_boss_tokens_request","client_recruitment_guild_subscribe"}),
        ("Housing", lambda s: s.startswith("client_housing_")),
        ("Player-to-player trading", lambda s: s.startswith("client_p2p_trading_")),
        ("Marketplace, auctions & CREDD", lambda s: "commodity" in s or "auction" in s or "credd" in s),
        ("Matching & PvP", lambda s: s.startswith("client_matching_")),
        ("Duels", lambda s: s.startswith("client_duel_") or s=="client_set_ignore_duel_requests"),
        ("Instances & raids", lambda s: "instance" in s or s=="client_raid_info_request"),
        ("Store, rewards & account items", lambda s: s.startswith("client_storefront_") or "reward" in s or "account_item" in s or s=="client_pending_account_item_claim" or s=="client_daily_login_rewards_request"),
        ("Crafting & tradeskills", lambda s: s.startswith("client_crafting_") or s.startswith("client_tradeskill_")),
        ("Galactic Archive (lore)", lambda s: s.startswith("client_galactic_archive_")),
        ("Titles", lambda s: s=="client_title_set"),
        ("Transport (taxi / vehicles)", lambda s: s in {"client_purchase_flight_path","client_rapid_transport","client_vehicle_board","client_vehicle_disembark"}),
        ("Public events & challenges", lambda s: "public_event" in s or s=="client_challenge_choice"),
        ("Options", lambda s: s=="client_options"),
        ("GM, cheat & commands", lambda s: s in {"client_cheat","client_game_command"}),
    ]
    for title, pred in rules:
        if pred(s) or pred(a):
            return title
    return "Uncategorized"

# priority order for sections
order = ["Session & handshake","Character management","Movement, entity & world state",
 "Spells & combat","Specs, AMPs & action sets","Items & inventory","Vendors","Loot","Mail",
 "Quests & dialog","Paths (Explorer/Scientist/Settler/Soldier)","Pets & vanity pets","Costumes",
 "Chat & social","Friends","Groups / parties","Guilds","Housing","Player-to-player trading",
 "Marketplace, auctions & CREDD","Matching & PvP","Duels","Instances & raids",
 "Store, rewards & account items","Crafting & tradeskills","Galactic Archive (lore)","Titles",
 "Transport (taxi / vehicles)","Public events & challenges","Keybindings","Telemetry & reporting",
 "Options","GM, cheat & commands","Uncategorized"]

groups = {}
for v, n, a, h in rows:
    groups.setdefault(cat(a), []).append((v, n, a, h))

total = len(rows)
n_done = sum(1 for v,_,_,_ in rows if v in done)
n_part = sum(1 for v,_,_,_ in rows if v in partial)

def status(v):
    if v in done: return "x"
    return " "

lines = []
lines.append("# Server opcodes to implement")
lines.append("")
lines.append("> Generated from the **bezgelor** server source (github.com/jrimmer/bezgelor, the")
lines.append("> kirmm.in WildStar emulator). These are the **client → server** opcodes the server")
lines.append("> has handlers for — i.e. every message the server *expects* a client to send.")
lines.append("> Openstar is the client, so each unchecked box is a client feature that must")
lines.append("> eventually build and send this packet (and parse the matching server reply).")
lines.append(">")
lines.append("> Opcode values are canonical NexusForever `GameMessageOpcode` ids (plus bezgelor's")
lines.append("> `@extra` additions). Source of truth: `apps/bezgelor_protocol/.../packet_registry.ex`")
lines.append("> (protocol-layer defaults) + `apps/bezgelor_world/.../handler_registration.ex`")
lines.append("> (world-layer, registered at runtime) + `.../opcode/table.ex`.")
lines.append("")
lines.append(f"**Coverage:** {n_done} implemented, {n_part} partial, {total - n_done - n_part} to do "
             f"(of {total} handled client opcodes).")
lines.append("")
lines.append("Legend: `[x]` implemented in Openstar · `[~]` partial · `[ ]` not started.")
lines.append("")
lines.append("---")
lines.append("")

for title in order:
    if title not in groups: continue
    items = sorted(groups[title], key=lambda t: t[0])
    d = sum(1 for v,_,_,_ in items if v in done)
    p = sum(1 for v,_,_,_ in items if v in partial)
    lines.append(f"## {title}  ({d}/{len(items)} done)")
    lines.append("")
    lines.append("| | Opcode | Message | Server handler |")
    lines.append("|---|---|---|---|")
    for v, n, a, h in items:
        box = "[x]" if v in done else ("[~]" if v in partial else "[ ]")
        h = h if h else "—"
        lines.append(f"| {box} | `0x{v:04X}` | {n} | `{h}` |")
    lines.append("")

# notes
lines.append("---")
lines.append("")
lines.append("## Notes")
lines.append("")
lines.append("- **Transport wrappers.** `ClientEncrypted` (0x0244) is a crypto envelope, not a")
lines.append("  feature; Openstar already wraps/unwraps it. `ClientPacked` (0x025C) and")
lines.append("  `ClientPackedWorld` (0x038C) are *multiplexing* wrappers that bundle several inner")
lines.append("  messages into one frame — implement these early, since many gameplay packets arrive")
lines.append("  inside them.")
lines.append("- **Keepalive.** Openstar sends opcode `0x0000` as an in-world keepalive; on the server")
lines.append("  that slot is `client_state` (StateHandler). The *pre-game* keepalive the server also")
lines.append("  accepts is `ClientPregameKeepAlive` (0x0241). Confirm which the real client uses in")
lines.append("  each phase.")
lines.append("- **Scope for MVP.** The login → realm → world → character-select → enter-world path is")
lines.append("  already complete (see the handshake notes). The next gameplay milestone needs, in")
lines.append("  rough order: Packed/PackedWorld unwrapping, EntityCommand/movement, EntitySelect,")
lines.append("  ClientEntityInteract, and the Options/combat-options packets the client sends right")
lines.append("  after entering the world.")

with open(OUT, "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(lines) + "\n")
print("wrote", OUT, "rows", total)
