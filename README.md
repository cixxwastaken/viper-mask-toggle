# Mask Toggle

A [VIper](https://github.com/viper-community/viper) mod for GTA VI: hold D-pad left, or press
Ctrl+Shift+M on the keyboard, to take your mask, bandana or face wrap off and put it back on.

- On foot it plays the game's own mask / bandana animation on the head, neck and right arm only,
  so you can keep walking; in a vehicle the change is instant.
- The mask goes on and comes off when the hand reaches the face, timed to the animation itself.
- It remembers each character's last mask (Jason's and Lucia's separately), after a restart too,
  even if you took it off in the wardrobe.
- Your companion (the other protagonist, nearby) takes their mask off and puts it on with yours.
- On the keyboard the key works on press (no hold needed). Change it on the mod's settings page
  or in Key Bindings (`[keys] toggle`; `"none"` turns it off).
- A tap stays the game's own (D-pad left is C4 detonate). Nothing changes while the phone or C4 is
  in your hand, during a cutscene, or while a mod menu is open.
- No menu, so it takes no F-key; settings are on its page in the launcher's Installed Mods tab
  (`viper_mask_toggle.ui.html`).

## Cost

A few reads of the game's own pad state every 50 ms (the keyboard key is read by VIper's own
hotkeys, at no extra cost); the phone, C4 and cutscene checks run only
when a hold starts and when it completes. Nothing runs every frame. The wardrobe catalog and the
weapon list are read once.

## Settings (`mods/viper_mask_toggle.toml`, `[mod]`)

| Setting | Default | What it does |
|---|---|---|
| `pad` | `true` | Toggle with the D-pad |
| `pad_button` | `Left` | `Left`, `Up`, `Down` or `Right` |
| `hold_ms` | `400` | How long to hold; `0` = on press |
| `controls` | empty | Extra game controls (`INPUT_*`, comma separated) that toggle the same way |
| `companion` | `true` | The companion's mask follows yours |
| `messages` | `true` | Help text when there's no saved mask |
| `anim` | `true` | Play the animation on foot |
| `swap_on` / `swap_off` | `0.2` / `0.42` | How far into the animation (0 to 1) the mask goes on / comes off |
| `anim_filter` | `BONEMASK_HEAD_NECK_AND_R_ARM` | Body parts the animation moves ([FILTERS.md](FILTERS.md); `0` = whole body) |
| `moving_instant` | `true` | With the whole-body animation, change instantly while moving |
| `trace` | `false` | Log the animation's progress after each change |

Keyboard (`[keys]`): `toggle = "Ctrl+Shift+M"` by default; any key or chord VIper accepts, or
`"none"`.

## Building

```powershell
cargo build --release --locked
```

The DLL is `target/x86_64-pc-windows-msvc/release/viper_mask_toggle.dll`; put it in VIper's
`mods` folder.

## License

GPL-3.0-or-later.
