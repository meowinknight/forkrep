# jaxe

An Xbox Series compatibility layer, tuned for stable frame pacing.

Licensed under GPL-3.0, see [LICENSE](LICENSE).

## In-game keys

| Key | What it does |
|---|---|
| F1 | Opens the key bindings menu |
| F3 | Shows and hides the stats panel (`JAXE_PANEL=1` starts it shown) |

The F1 menu also changes which **keyboard and mouse inputs press which controller input**: A/B/X/Y, bumpers, triggers, stick clicks, Menu and View, the D-pad, and the keys that move and look (the left and right stick). The mouse buttons (`LMB`, `RMB`, `MMB`) can be bound too. The starting keys are the plain keyboard layout, or the PC layout with the mouse when `JAXE_KBM_PC=1`.

In the menu: Up/Down select a line, Enter then the new key (or a mouse button) replaces its keys, Insert adds a second key to a controller line, Delete puts the line back to its default, Esc closes. A key can press only one controller input, so taking a key moves it from where it was; the menu's own keys cannot be given away. The keyboard and mouse do nothing in the game while the menu is open.

Changes are kept in `%LOCALAPPDATA%\jaxe\keys.txt` (menu and panel keys) and `pad.txt` (controller keys), plain text you can edit (`pad.a = LSHIFT ENTER`, `pad.lt = none`).
