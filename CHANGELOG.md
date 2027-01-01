# Changelog

## v2.0.0

- Keyboard support: Ctrl+Shift+M takes your mask off and puts it back on, on press (no hold needed; C4 detonate isn't on it). The phone, C4, cutscene and mod-menu checks apply to it too.
- The settings page has a "Toggle key" box: click it and press a key or combination to rebind, Backspace to turn the key off. The key also shows in Key Bindings (`[keys] toggle`).
- The help text names your own controls (for example "hold D-pad left or press Ctrl+Shift+M").

## v1.0.0

- Hold D-pad left (400 ms, `hold_ms`) to take your mask, bandana or face wrap off and put it back on; a tap stays C4 detonate.
- On foot, plays the game's own mask / bandana animation on the head, neck and right arm only, so you can keep walking. In a vehicle the change is instant.
- The mask goes on and comes off when the hand reaches the face, timed to the animation itself.
- Remembers each character's last mask (Jason's and Lucia's separately), after a restart too.
- Your companion (the other protagonist, within 40 m) takes their mask off and puts it on with yours (`companion = false` to turn this off).
- Nothing changes while the phone or C4 is in your hand, during a cutscene, or while a mod menu is open.
- Settings page in the launcher (D-pad button, hold time, companion, help text, animation and its timing).
- No menu: the launcher gives the mod no menu key and lists no menu row (`viper::no_menu!()`; needs a VIper launcher with this support).
