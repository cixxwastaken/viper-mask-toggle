# Changelog

## v1.0.0

- Hold D-pad left (400 ms, `hold_ms`) to take your mask, bandana or face wrap off and put it back on; a tap stays C4 detonate.
- Keyboard: Ctrl+Shift+M toggles on press; rebind it on the settings page or in Key Bindings (`[keys] toggle`, `"none"` to turn it off).
- On foot, plays the game's own mask / bandana animation on the head, neck and right arm only, so you can keep walking. In a vehicle the change is instant.
- The mask goes on and comes off when the hand reaches the face, timed to the animation itself.
- Remembers each character's last mask (Jason's and Lucia's separately), after a restart too.
- Your companion (the other protagonist, within 40 m) takes their mask off and puts it on with yours (`companion = false` to turn this off).
- Nothing changes while the phone or C4 is in your hand, during a cutscene, or while a mod menu is open.
- Settings page in the launcher (D-pad button, hold time, keyboard key, companion, help text, animation and its timing).
- No menu: the launcher gives the mod no menu key and lists no menu row (`viper::no_menu!()`; needs a VIper launcher with this support).
