# Layout format

**English** · [Deutsch](layouts.de.md)

The easiest way to build the panel is the **desktop app**: **Design the interface** opens the designer
(drag game functions onto a 16:9 grid, set label, icon and colour line). **Layout settings** hold name,
colours, ships, power distribution, copy, share and delete; **My presets** saves a state you can restore
later. Only **Save** writes the file; invalid keys are rejected with an error message. Nothing is edited
on phones and tablets: they always show the interface of the layout selected on the PC.

Everything the designer can do is also in the JSON file and can be edited by hand. The interface itself
lives in the `phone` field (see below). `pages` and `groups` provide the template for buttons and the
power module; layouts without `phone` get an interface built from them the first time they are opened
in the designer.

Every `.json` file in the layout folder is one layout, usually one per ship. The file name (without
`.json`) is the ID. Changes take effect as soon as you select the layout again in the desktop app. Broken
files are shown in red with an error message.

Where is the folder? The desktop app shows the path under **Connect device**. On Windows it is usually
`%APPDATA%\Screen Citizen\config\layouts`.

```jsonc
{
  "name": "Drake Cutlass Black",          // display name in the layout picker
  "description": "Optional",
  "theme": {                              // optional, otherwise default colours
    "mfd": "auto",                        // MFD colours: "auto" = by detected ship,
                                          // or fixed: rsi, aegis, anvil, drake, origin, misc, crusader,
                                          // argo, cnou, esperia, aopoa, banu, gatac, mirai, kruger, greycat;
                                          // omit = use your own colours below
    "background": "#030609",              // own colours (also the fallback when "auto" knows no ship)
    "surface": "#1f262e",                 // button background
    "accent": "#4aa8ff",                  // highlight colour: active buttons, bars, markers
    "text": "#e7eff8",
    "radius": 14,                         // corner radius in pixels
    "font": "system-ui, sans-serif"       // empty/default = system font (SF Pro, Segoe UI, else Inter)
  },
  "pages": [
    {
      "id": "flight",                     // unique within the layout
      "title": "Flight",                  // tab title
      "columns": 4,                       // grid columns (1–12)
      "groups": [
        {
          "title": "Takeoff & landing",   // optional
          "buttons": [
            {
              "id": "landing_gear",       // unique within the layout
              "label": "Landing gear",
              "key": "N",                 // key or combination, e.g. "LAlt+N"
              "mode": "tap",              // tap | hold | long
              "holdMs": 1000,             // only for "long": hold duration
              "toggle": true,             // button lights up on/off alternately
              "color": "#ff6b5b",         // own accent colour
              "span": 2                   // width in columns
            }
          ]
        }
      ]
    }
  ]
}
```

Each button also has `"rows"` (height in rows, default 1) and optionally `"col"`/`"row"` (fixed grid
position, starting at 1). Without a position it is placed automatically.

## Power module (power distribution)

A group can contain a power module instead of, or in addition to, buttons. It shows the power plant's
segments and one column with **+** and **−** per component.

```jsonc
{
  "title": "Power distribution",
  "power": {
    "total": 12,                 // power plant segments
    "reset": "F8",               // optional: key for "reset distribution"
    "components": [
      { "id": "pw_weapons", "label": "", "icon": "weapons", "max": 6, "start": 3, "up": "F5", "down": "LAlt+F5" }
    ]
  }
}
```

| Field | Meaning |
|---|---|
| `icon` | `weapons`, `shields`, `thrusters`, `quantum`, `coolers`, `lifesupport`, `radar`, `tractor`, `other` |
| `label` | empty = name matching the icon in the selected language |
| `max` | usable segments of this component **with your loadout** |
| `start` | value after boarding or after "Reset" |
| `up` / `down` | keys for more/less power; without a key the button is greyed out |

Component IDs must be unique across the whole layout. Internally the buttons are called `<id>.up`,
`<id>.down` and `<module-id>.reset`.

**Important:** the game does not expose the real distribution. The display counts what was pressed on
the panel and caps it at `max` and `total`. If you change the distribution another way (mouse in game,
damage), use "Reset" to bring it back in line. Which keys Star Citizen offers for power distribution is
listed in the game under Options → Keybindings; give unbound actions a key there and enter the same key
here.

## Ships and automatic values

A layout can be assigned to ships (in the designer under "Ships" or in the file):

```json
"ships": ["MISC_Prospector", "DRAK_Cutlass_Black"]
```

When you board one of these ships in the game, the panel switches to this layout automatically.
Paint variants and special editions with the same name count as well.

A power module with `"auto": true` takes total segments and maximum values from the detected ship (or,
if none is detected, from the first ship in `ships`). Components are matched by their `id` or `icon`
(`weapons`, `shields`, `thrusters`, `coolers`, `radar`, `lifesupport`, `tractor`, `mining`, `salvage`).
The data has no value for quantum, so that one stays as entered. In the designer you can also copy a
ship's values in permanently ("Take values from ship").

The values come from the [Star Citizen Wiki API](https://api.star-citizen.wiki) and apply to the
standard loadout. They are bundled with the program (`web/src/data/ships.json`), so no internet is
needed. Update: `node scripts/update-ships.mjs`.

### Detection via Game.log

The server only reads the text file `Game.log` that Star Citizen writes itself (no access to game
memory, no changes to game files).

**Finding the game folder:** on first start Screen Citizen searches all drives for `StarCitizen\LIVE`
(or `PTU`, `EPTU`, `HOTFIX`, `TECH-PREVIEW`): first in the usual places (`Program Files\Roberts Space
Industries`, `RSI`, `Games` …), then up to three folder levels deep. If nothing is found, it searches
again every minute and the welcome dialog asks for the folder. The folder can be entered at any time in
the **Settings** (gear icon), for example `D:\RSI`, `D:\Games\StarCitizen` or `…\LIVE` directly; the path
is saved in `settings.json` and is also used for the keybinding import. Fixed file: `--game-log …`,
turn off: `--no-game-log`.

**What is detected** (game version 4.x): boarding and leaving a ship via the comms channel messages
("You have joined channel '<ship> : <owner>'"), pilot seat via quantum/navigation lines, death,
destroyed ships, armistice zone, monitored space, jurisdiction, contracts and objectives, quantum
target and arrival, joining a server. The panel shows this in the "Game events" tool and uses it for the
automatic layout switch. These log lines were taken from real game logs; the game may change them in
future patches.

### Automatic layout switch

When you board a ship, the panel switches to the layout whose `ships` contains that ship. If the ship
has no layout of its own, it returns to the default. With **Connect to the game** set up, a layout with
`"mode": "mining"`, `"salvage"` or `"scan"` also appears while you do that, and the previous layout comes
back afterwards (`"none"`: never). When you leave the ship the layout stays; the phone
jumps to the on-foot page by itself (see `foot` below). Can be turned off in the settings.

## Language

The interface is available in English and German. Labels in layouts are your own text and are not
translated. A layout can carry `"lang": "en"` or `"lang": "de"`: the panel then shows it only in that
language. Layouts without `lang` always appear.

## Actions and keybinding import

Instead of just a key, a button can carry an **action from the game**, e.g.
`"action": "v_toggle_landing_system"`. When importing keybindings (keyboard icon in the panel,
`POST /api/keybinds/import`), Screen Citizen sets `key` and `mode` of all buttons with an action to the
binding from the player's `actionmaps.xml`. If there is no own binding, the game's default binding
applies. Actions that are only bound to mouse or joystick stay unchanged.

In the power module the fields are `upAction`/`downAction` per component and `resetAction`.

## Interface for phone and tablet (`phone`)

```jsonc
"phone": {
  "columns": 16,                // 8 to 24; the rows follow from the 16:9 format
  "pages": [
    { "id": "flight", "title": "Flight", "buttons": [
      { "id": "ph-gear", "label": "Landing gear", "key": "N", "icon": "ic:landing-gear",
        "color": "#36c6f4",     // optional: colour line at the top of the button
        "col": 1, "row": 1, "span": 3, "rows": 2 }
    ] }
  ]
}
```

A free grid without groups: every button has a position (`col`/`row`) and size (`span`/`rows`) in grid
cells. `icon` is a built-in icon (`ic:<name>`) or an emoji. The layout's power distribution appears on the
phone automatically after the first ship page. Button IDs must be unique across the whole layout. Swiping
changes the page; in landscape you see the whole grid at once.

**Displays:** a button with `"show"` is a display instead: `shields`, `hull`, `fuel`, `quantum`, `warnings`, `contract`,
`flight`, `countermeasures`, `vitals` or `place`. It needs **Connect to the game**, never triggers anything, and its `key` is ignored.

**Actions without a key:** `"direct": true` marks a button whose `action` has no key in the game. It only
works while the game is connected; its `key` is a placeholder and is never pressed.

**On foot and in the ship:** a page with `"foot": true` is an on-foot page. On the phone, on-foot pages
always come first, then the ship pages, then power (page 1 on foot, page 2 in the ship, page 3 power).
The phone jumps to the on-foot page by itself when you leave the ship and to the first ship page when you
board. If a layout has no on-foot page of its own, the phone shows the pages of the layout with
`"onFoot": true` (template "On foot").

Extra tools such as trade routes, mining, ship data, timers and notes are no longer part of the layout;
they live in the desktop app. Old layout files with `widget` groups or `phone` positions on individual
buttons are still read; those fields are ignored and dropped on save.

The desktop app loads trade and mining prices directly from the free [UEX API](https://uexcorp.space)
(`api.uexcorp.uk`, no account). This is the only internet connection, and it is only active when you open
these tools.

## Macros (several keys in a row)

A button can trigger further steps after its key:

```json
{ "id": "depart", "label": "Flight ready + clearance", "key": "RAlt+R", "action": "v_flightready",
  "then": [{ "delayMs": 3000, "key": "LAlt+N", "action": "v_atc_request", "label": "Request landing" }] }
```

`delayMs` is the pause before the step (default 300), `holdMs` holds the key. At most 20 steps and 30
seconds in total. While the game is connected, each step goes straight to the game if it offers the action; if
it refuses a step, the macro stops there. A macro button cannot be `hold`. In the designer: select a button → "Then press more
keys (macro)".

## Sharing and templates

"Add layout" in the layout picker shows the templates, an empty layout, and pasting a code from friends
(`SC1:…`) or a `.json` file. "Share" creates that code or file. A code contains only the layout, no keys.

## Stream overlay (OBS)

The settings show an address for an OBS browser source. It shows the game events on a transparent
background and has **its own key that can only watch**: it cannot trigger keys or change layouts. "New
address" invalidates the old one.

## Modes

| `mode` | Behaviour |
|---|---|
| `tap` | Short key press (default) |
| `hold` | Key stays pressed as long as the finger is on the button |
| `long` | Key is held for `holdMs` milliseconds (e.g. exiting a seat) |

## Key names

Letters `A`–`Z`, digits `0`–`9`, `F1`–`F12`, `Esc`, `Tab`, `Enter`, `Space`, `Backspace`,
`LShift`/`RShift`, `LCtrl`/`RCtrl`, `LAlt`/`RAlt`, `Up`/`Down`/`Left`/`Right`, `Insert`, `Delete`,
`Home`, `End`, `PageUp`, `PageDown`, numpad `Num0`–`Num9`, `NumPlus`, `NumMinus`, `NumMultiply`,
`NumDivide`, `NumPeriod`, `NumEnter`, and `Minus`, `Equals`, `LBracket`, `RBracket`, `Semicolon`,
`Apostrophe`, `Grave`, `Backslash`, `Comma`, `Period`, `Slash`. The spellings from Star Citizen's
keybind files (`lalt`, `np_1`, …) work too.

Letters mean the **position on a US keyboard** (scan code), the way Star Citizen names them internally.
On a German keyboard `Y` and `Z` are therefore swapped. Whether Star Citizen sees it the same way on your
setup is one of the first things to test: try one button with `Y` and one with `Z`.

## Important: in-game state

Star Citizen has no interface through which the panel could read the real state (landing gear down,
shields on …). Toggle buttons only show how often you pressed them. Use ⟲ to reset the display when it no
longer matches the game.
