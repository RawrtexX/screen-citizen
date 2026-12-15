#!/usr/bin/env python3
"""Erzeugt die mitgelieferten Beispiel-Layouts in layouts/ (Deutsch und Englisch).

Jeder Knopf trägt die Aktion des Spiels (`action`). Die Tasten hier sind die
Standardbelegung; „Tastenbelegung importieren“ im Panel passt sie an die eigene an.
Aufruf: python3 scripts/make-layouts.py
"""
import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEFAULTS = {a["action"]: a for a in json.loads((ROOT / "crates/sc-core/data/sc-default-bindings.json").read_text())["actions"]}

MODS = {"lalt": "LAlt", "ralt": "RAlt", "lctrl": "LCtrl", "rctrl": "RCtrl", "lshift": "LShift", "rshift": "RShift"}
NAMES = {"tab": "Tab", "backspace": "Backspace", "lbracket": "LBracket", "rbracket": "RBracket", "comma": "Comma"}


def key_of(action: str) -> str:
    toks = DEFAULTS[action]["input"].split("+")
    if any(t.startswith(("mouse", "mwheel", "maxis")) for t in toks):
        raise ValueError(f"{action}: Maus-Belegung kann nicht gesendet werden")
    mods = [MODS[t.lower()] for t in toks if t.lower() in MODS]
    rest = [t for t in toks if t.lower() not in MODS]
    if not rest:
        return "+".join(mods)
    k = rest[0]
    k = NAMES.get(k.lower(), k.upper() if len(k) <= 3 else k.capitalize())
    return "+".join(mods + [k])


def mode_of(action: str):
    m = DEFAULTS[action]["mode"]
    if m.startswith("delayed_press") or m.startswith("delayed_hold"):
        return {"mode": "long", "holdMs": 1500 if "medium" in m else 2500 if "long" in m else 800}
    if m.startswith("hold"):
        return {"mode": "hold"}
    return {}


def btn(id, de, en, action=None, key=None, lang="de", **extra):
    b = {"id": id, "label": de if lang == "de" else en}
    if action:
        b["key"] = key or key_of(action)
        b.update(mode_of(action))
        b["action"] = action
    else:
        b["key"] = key
    b.update(extra)
    return b


def power(lang):
    def comp(id, icon, maxv, start, up=None, down=None):
        c = {"id": id, "label": "", "icon": icon, "max": maxv, "start": start}
        if up:
            c["up"] = key_of(up)
            c["upAction"] = up
        if down:
            c["down"] = key_of(down)
            c["downAction"] = down
        return c
    return {
        "title": "Energieverteilung" if lang == "de" else "Power distribution",
        "power": {
            "total": 12,
            "auto": True,
            "reset": key_of("v_engineering_assignment_reset"),
            "resetAction": "v_engineering_assignment_reset",
            "components": [
                comp("pw_weapons", "weapons", 6, 3, "v_engineering_assignment_weapons_increase", "v_engineering_assignment_weapons_decrease"),
                comp("pw_thrusters", "thrusters", 6, 3, "v_engineering_assignment_engine_increase", "v_engineering_assignment_engine_decrease"),
                comp("pw_shields", "shields", 6, 3, "v_engineering_assignment_shields_increase", "v_engineering_assignment_shields_decrease"),
                comp("pw_coolers", "coolers", 6, 2),
            ],
        },
    }


def group(title_de, title_en, lang, buttons):
    return {"title": title_de if lang == "de" else title_en, "buttons": buttons}


def standard(lang):
    B = lambda *a, **k: btn(*a, lang=lang, **k)
    return {
        "name": "Standard (alle Schiffe)" if lang == "de" else "Standard (all ships)",
        "description": ("Alle wichtigen Schiffsfunktionen. Tasten = Standardbelegung, mit „Tastenbelegung importieren“ an deine anpassen."
                        if lang == "de" else "All important ship functions. Keys = default bindings, use “Import key bindings” to match yours."),
        "theme": {"background": "#030609", "surface": "#1f262e", "accent": "#4aa8ff", "text": "#e7eff8", "radius": 14, "font": "-apple-system, BlinkMacSystemFont, 'Inter Variable', 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif", "mfd": "auto"},
        "pages": [
            {"id": "flight", "title": "Flug" if lang == "de" else "Flight", "columns": 4, "groups": [
                group("Start & Landung", "Take-off & landing", lang, [
                    B("flight_ready", "Flight Ready", "Flight Ready", "v_flightready", span=2, color="#3ddc84"),
                    B("landing_gear", "Fahrwerk", "Landing gear", "v_toggle_landing_system", toggle=True),
                    B("request_landing", "Landeerlaubnis", "Request landing", "v_atc_request"),
                    B("depart", "Startklar + Freigabe", "Ready + clearance", "v_flightready", span=2, color="#3ddc84",
                      then=[step("v_atc_request", "Landeerlaubnis" if lang == "de" else "Request landing", 3000)]),
                    B("vtol", "VTOL", "VTOL", "v_vtol_toggle", toggle=True),
                    B("autoland", "Autoland (halten)", "Autoland (hold)", "v_autoland"),
                    B("docking", "Andocken", "Docking", "v_toggle_docking_request"),
                    B("cargo_request", "Ladezone", "Cargo loading", "v_atc_loading_area_request"),
                ]),
                group("Flugmodus", "Flight mode", lang, [
                    B("master_mode", "NAV / SCM", "NAV / SCM", "v_master_mode_cycle_long", span=2),
                    B("decoupled", "Entkoppelt", "Decoupled", "v_ifcs_vector_decoupling_toggle", toggle=True),
                    B("cruise", "Tempomat", "Cruise", "v_ifcs_throttle_swap_mode", toggle=True),
                    B("free_look", "Freie Sicht", "Free look", "v_view_freelook_mode"),
                    B("look_ahead", "Vorausschau", "Look ahead", "v_look_ahead_enable", toggle=True),
                    B("headlights", "Licht", "Lights", "v_lights", toggle=True),
                    B("light_amp", "Restlicht", "Light amp", "v_light_amplification_toggle", toggle=True),
                ]),
            ]},
            {"id": "systems", "title": "Systeme" if lang == "de" else "Systems", "columns": 4, "groups": [
                power(lang),
                group("Systeme", "Systems", lang, [
                    B("power", "Energie", "Power", "v_power_toggle", toggle=True, color="#ffb547"),
                    B("engines", "Triebwerke", "Engines", "v_power_toggle_thrusters", toggle=True),
                    B("shields", "Schilde", "Shields", "v_power_toggle_shields", toggle=True),
                    B("weapons", "Waffen", "Weapons", "v_power_toggle_weapons", toggle=True),
                ]),
                group("Sitz", "Seat", lang, [
                    B("scan_mode", "Scan-Modus", "Scan mode", "v_toggle_scan_mode"),
                    B("ping", "Ping (halten)", "Ping (hold)", "v_invoke_ping"),
                    B("exit_seat", "Aussteigen", "Exit seat", key="Y", mode="long", holdMs=1000, action="pl_exit"),
                    B("emergency_exit", "Notausstieg", "Emergency exit", "v_emergency_exit", color="#ff6b5b"),
                ]),
            ]},
            {"id": "combat", "title": "Kampf" if lang == "de" else "Combat", "columns": 4, "groups": [
                group("Abwehr", "Countermeasures", lang, [
                    B("decoy", "Täuschkörper", "Decoy", "v_weapon_countermeasure_decoy_launch", span=2, rows=2, color="#ff9f43"),
                    B("noise", "Störsender", "Noise", "v_weapon_countermeasure_noise_launch", span=2, rows=2, color="#a29bfe"),
                    B("decoy_more", "Salve +", "Burst +", "v_weapon_countermeasure_decoy_burst_increase"),
                    B("decoy_less", "Salve −", "Burst −", "v_weapon_countermeasure_decoy_burst_decrease"),
                ]),
                group("Waffen & Ziele", "Weapons & targets", lang, [
                    B("gimbal", "Gimbal", "Gimbal", "v_weapon_gimbals_state_toggle", toggle=True),
                    B("aim_mode", "Zielmodus", "Aim mode", "v_weapon_aim_type_cycle"),
                    B("missiles_more", "Raketen +", "Missiles +", "v_weapon_increase_max_missiles"),
                    B("missiles_reset", "Raketen ⟲", "Missiles ⟲", "v_weapon_reset_max_missiles"),
                    B("auto_target", "Auto-Ziel", "Auto target", "v_auto_targeting_toggle_long", toggle=True),
                    B("target_unlock", "Ziel lösen", "Unlock target", "v_target_unlock"),
                    B("hail", "Anfunken", "Hail", "v_target_hail"),
                    B("self_destruct", "Selbstzerstörung", "Self destruct", "v_self_destruct", color="#ff3b30"),
                ]),
            ]},
            {"id": "nav", "title": "Navigation", "columns": 4, "groups": [
                group("Karten", "Maps", lang, [
                    B("mobiglas", "mobiGlas", "mobiGlas", "mobiglas", span=2),
                    B("starmap", "Sternkarte", "Star map", "v_starmap", span=2),
                ]),
                group("Kommunikation", "Comms", lang, [
                    B("accept", "Annehmen", "Accept", "notification_accept", span=2, color="#3ddc84"),
                    B("portlocks", "Ports sperren", "Port locks", "v_toggle_all_portlocks", toggle=True),
                    B("eject", "Schleudersitz", "Eject", "v_eject", color="#ff3b30"),
                ]),
            ]},
            info(lang),
            trade(lang),
            tools(lang),
        ],
    }


def step(action, label, delay=300):
    """Weiterer Schritt eines Makros."""
    st = {"delayMs": delay, "key": key_of(action), "action": action, "label": label}
    m = mode_of(action)
    if m.get("mode") == "long":
        st["holdMs"] = m["holdMs"]
    return st


def info(lang):
    de = lang == "de"
    return {"id": "info", "title": "Info", "columns": 4, "groups": [
        {"title": "Spielgeschehen" if de else "Game activity", "widget": {"type": "log"}},
        {"title": "Schiff" if de else "Ship", "widget": {"type": "loadout"}},
    ]}


def trade(lang):
    de = lang == "de"
    return {"id": "trade", "title": "Handel" if de else "Trade", "columns": 4, "groups": [
        {"title": "Handelsrouten" if de else "Trade routes", "widget": {"type": "trade"}},
    ]}


def on_foot(lang):
    B = lambda *a, **k: btn(*a, lang=lang, **k)
    de = lang == "de"
    return {
        "name": "Zu Fuß" if de else "On foot",
        "description": ("Wechselt automatisch hierher, wenn du dein Schiff verlässt." if de
                        else "Switches here automatically when you leave your ship."),
        "onFoot": True,
        "theme": {"background": "#04070a", "surface": "#1d242c", "accent": "#5ac8fa", "text": "#e7eff8", "radius": 14, "font": "-apple-system, BlinkMacSystemFont, 'Inter Variable', 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif"},
        "pages": [
            {"id": "foot", "title": "Zu Fuß" if de else "On foot", "columns": 4, "groups": [
                group("Ausrüstung", "Gear", lang, [
                    B("helmet", "Helm", "Helmet", "toggleEquipHelmet", toggle=True),
                    B("flashlight", "Taschenlampe", "Flashlight", "toggle_flashlight", toggle=True),
                    B("visor_wipe", "Visier wischen", "Wipe visor", "visor_wipe"),
                    B("holster", "Waffe weg", "Holster", "holster"),
                    B("inventory", "Inventar", "Inventory", "pc_pit_inventory", span=2),
                    B("mobiglas", "mobiGlas", "mobiGlas", "mobiglas", span=2),
                ]),
                group("Waffen", "Weapons", lang, [
                    B("primary", "Primär", "Primary", "select_primary_pit"),
                    B("secondary", "Sekundär", "Secondary", "select_secondary_pit"),
                    B("sidearm", "Pistole", "Sidearm", "select_sidearm_pit"),
                    B("gadget", "Gadget", "Gadget", "select_gadget_pit"),
                    B("firemode", "Feuermodus", "Fire mode", "weapon_change_firemode"),
                    B("stance", "Haltung", "Stance", "toggle_lowered"),
                ]),
                group("Sonstiges", "Other", lang, [
                    B("starmap", "Sternkarte", "Star map", "v_starmap", span=2),
                    B("third_person", "3. Person", "Third person", "thirdperson", toggle=True),
                    B("rescue", "Rettung rufen", "Call rescue", "downedRevivalRequest", color="#ff6b5b"),
                ]),
            ]},
            info(lang),
        ],
    }


def tools(lang):
    de = lang == "de"
    return {"id": "tools", "title": "Werkzeuge" if de else "Tools", "columns": 4, "groups": [
        {"title": "Timer" if de else "Timers", "widget": {"type": "timer", "presets": [
            {"label": "5 min", "minutes": 5},
            {"label": "15 min", "minutes": 15},
            {"label": "30 min", "minutes": 30},
            {"label": "1 h", "minutes": 60},
            {"label": "Raffinerie" if de else "Refinery", "minutes": 180},
        ]}},
        {"title": "Startcheckliste" if de else "Pre-flight checklist", "widget": {"type": "checklist", "items": (
            ["Helm auf", "Türen und Rampe zu", "Flight Ready", "Quantum-Treibstoff geprüft", "Ziel in der Sternkarte gesetzt", "Abflug angefragt"]
            if de else
            ["Helmet on", "Doors and ramp closed", "Flight Ready", "Quantum fuel checked", "Destination set in star map", "Departure requested"])}},
        {"title": "Notizen" if de else "Notes", "widget": {"type": "notes"}},
    ]}


def mining(lang):
    B = lambda *a, **k: btn(*a, lang=lang, **k)
    return {
        "name": "Mining (Prospector, MOLE)" if lang == "de" else "Mining (Prospector, MOLE)",
        "description": "Bergbau mit Scan, Modulen und Ladung." if lang == "de" else "Mining with scanning, modules and cargo.",
        "ships": ["MISC_Prospector", "ARGO_MOLE"],
        "theme": {"background": "#090602", "surface": "#2c2721", "accent": "#ffb547", "text": "#f6f0e9", "radius": 14, "font": "-apple-system, BlinkMacSystemFont, 'Inter Variable', 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif", "mfd": "auto"},
        "pages": [
            {"id": "mining", "title": "Mining", "columns": 4, "groups": [
                group("Modus", "Mode", lang, [
                    B("industrial_mode", "Mining-Modus", "Mining mode", "v_cycle_industrial_mode", span=2, color="#ffb547"),
                    B("scan_mode", "Scan-Modus", "Scan mode", "v_toggle_scan_mode"),
                    B("ping", "Ping (halten)", "Ping (hold)", "v_invoke_ping"),
                    B("beam", "Strahl hoch/niedrig", "Beam high/low", "v_mining_use_permanent_modifier"),
                ]),
                group("Module", "Modules", lang, [
                    B("module1", "Modul 1", "Module 1", "v_mining_use_consumable1"),
                    B("module2", "Modul 2", "Module 2", "v_mining_use_consumable2"),
                    B("module3", "Modul 3", "Module 3", "v_mining_use_consumable3"),
                    B("jettison", "Ladung abwerfen", "Jettison cargo", "v_jettison_volatile_cargo", color="#ff6b5b"),
                ]),
                power(lang),
                group("Schiff", "Ship", lang, [
                    B("flight_ready", "Flight Ready", "Flight Ready", "v_flightready", color="#3ddc84"),
                    B("landing_gear", "Fahrwerk", "Landing gear", "v_toggle_landing_system", toggle=True),
                    B("headlights", "Licht", "Lights", "v_lights", toggle=True),
                    B("exit_seat", "Aussteigen", "Exit seat", key="Y", mode="long", holdMs=1000, action="pl_exit"),
                ]),
            ]},
            {"id": "refinery", "title": "Raffinerie" if lang == "de" else "Refinery", "columns": 4, "groups": [
                {"title": "Erz und Raffinerie" if lang == "de" else "Ore and refinery", "widget": {"type": "mining"}},
            ]},
            info(lang),
        ],
    }


def salvage(lang):
    B = lambda *a, **k: btn(*a, lang=lang, **k)
    return {
        "name": "Bergung (Vulture, Reclaimer)" if lang == "de" else "Salvage (Vulture, Reclaimer)",
        "description": "Bergungsköpfe, Gimbal und Fokus." if lang == "de" else "Salvage heads, gimbal and focus.",
        "ships": ["DRAK_Vulture", "AEGS_Reclaimer"],
        "theme": {"background": "#050703", "surface": "#242922", "accent": "#8bd450", "text": "#edf2ea", "radius": 14, "font": "-apple-system, BlinkMacSystemFont, 'Inter Variable', 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif", "mfd": "auto"},
        "pages": [
            {"id": "salvage", "title": "Bergung" if lang == "de" else "Salvage", "columns": 4, "groups": [
                group("Feuer", "Fire", lang, [
                    B("fire_left", "Kopf links", "Left head", "v_salvage_toggle_fire_left", toggle=True),
                    B("fire_right", "Kopf rechts", "Right head", "v_salvage_toggle_fire_right", toggle=True),
                    B("fire_fracture", "Zerlegen", "Fracture", "v_salvage_toggle_fire_fracture", toggle=True),
                    B("fire_disintegrate", "Auflösen", "Disintegrate", "v_salvage_toggle_fire_disintegrate", toggle=True),
                ]),
                group("Fokus", "Focus", lang, [
                    B("focus_all", "Alle", "All", "v_salvage_focus_all_heads"),
                    B("focus_left", "Links", "Left", "v_salvage_focus_left"),
                    B("focus_right", "Rechts", "Right", "v_salvage_focus_right"),
                    B("focus_fracture", "Zerlegen", "Fracture", "v_salvage_focus_fracture"),
                    B("gimbal", "Gimbal", "Gimbal", "v_salvage_toggle_gimbal_mode", toggle=True),
                    B("gimbal_reset", "Gimbal ⟲", "Gimbal ⟲", "v_salvage_reset_gimbal"),
                    B("industrial_mode", "Bergungs-Modus", "Salvage mode", "v_cycle_industrial_mode", span=2, color="#8bd450"),
                ]),
                power(lang),
                group("Schiff", "Ship", lang, [
                    B("flight_ready", "Flight Ready", "Flight Ready", "v_flightready", color="#3ddc84"),
                    B("landing_gear", "Fahrwerk", "Landing gear", "v_toggle_landing_system", toggle=True),
                    B("headlights", "Licht", "Lights", "v_lights", toggle=True),
                    B("exit_seat", "Aussteigen", "Exit seat", key="Y", mode="long", holdMs=1000, action="pl_exit"),
                ]),
            ]},
        ],
    }


def main():
    out = ROOT / "layouts"
    for f in out.glob("*.json"):
        f.unlink()
    for name, fn in [("standard", standard), ("mining", mining), ("salvage", salvage), ("zu-fuss", on_foot)]:
        for lang in ("de", "en"):
            stem = "on-foot" if name == "zu-fuss" and lang == "en" else name
            file = out / (f"{stem}.json" if lang == "de" or stem == "on-foot" else f"{stem}-en.json")
            data = fn(lang)
            data = {"lang": lang, **data}
            file.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
            print("geschrieben:", file.name)


if __name__ == "__main__":
    main()
