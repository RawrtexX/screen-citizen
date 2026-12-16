#!/usr/bin/env python3
"""Erzeugt crates/sc-core/data/sc-default-bindings.json: die Standard-Tastenbelegung von
Star Citizen (nur Tastatur), damit Screen Citizen weiß, welche Taste eine Aktion hat, wenn
der Spieler sie nicht geändert hat. (Die actionmaps.xml des Spielers enthält nur Änderungen.)

Quelle: die aus dem Spiel extrahierte Tabelle des Projekts quartermaster
(https://github.com/NickHolmes-de/quartermaster, MIT-Lizenz, Copyright (c) 2026 NickHolmes-de).

Aufruf: python3 scripts/update-default-bindings.py
"""
import json
import pathlib
import re
import urllib.request

SRC = "https://raw.githubusercontent.com/NickHolmes-de/quartermaster/HEAD/src/Backend/Mags.Core/Game/Bindings/DefaultActions.g.cs"
OUT = pathlib.Path(__file__).resolve().parent.parent / "crates" / "sc-core" / "data" / "sc-default-bindings.json"

ROW = re.compile(r'new\("([^"]*)", "([^"]*)", "([^"]*)", "([^"]*)", "([^"]*)", "([^"]*)"\)')


def main() -> None:
    text = urllib.request.urlopen(SRC, timeout=60).read().decode("utf-8")
    version = re.search(r"From (\S+), ([^,]+), ([\d.]+)", text)
    actions = []
    seen = set()
    for amap, action, binding, mode, category, label in ROW.findall(text):
        if not binding.startswith("kb1_"):
            continue
        key = (amap, action)
        if key in seen:
            continue
        seen.add(key)
        actions.append({
            "map": amap,
            "action": action,
            "input": binding[4:],
            "mode": mode,
            "category": category,
            "label": label.replace("\\n", " "),
        })
    data = {
        "source": "Star Citizen default profile, via github.com/NickHolmes-de/quartermaster (MIT)",
        "gameVersion": version.group(3) if version else "",
        "actions": actions,
    }
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(data, ensure_ascii=False, indent=0) + "\n", encoding="utf-8")
    print(f"{len(actions)} Aktionen nach {OUT} geschrieben")


if __name__ == "__main__":
    main()
