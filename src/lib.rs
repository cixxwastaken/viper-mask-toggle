//! Mask Toggle: holding D-pad left (or pressing Ctrl+Shift+M) takes the player's mask / bandana /
//! face wrap off, and puts it back on. A tap of D-pad left stays the game's own (C4 detonate).
//!
//! The mod remembers the last face covering it took off, for each character (Jason's and Lucia's
//! separately), and keeps it: a press with nothing on the face puts that one on, after a restart
//! too, even when the player took it off in the wardrobe. The companion (the other protagonist,
//! nearby) follows: their own mask comes off or goes on with the player's.
//!
//! | Action   | Default            | What it does                                   |
//! |----------|--------------------|------------------------------------------------|
//! | (pad)    | hold D-pad left    | takes the face covering off / puts it back on  |
//! | `toggle` | Ctrl+Shift+M       | the same, from the keyboard (on press)         |
//!
//! The keyboard key fires on press (no hold: C4 detonate isn't on it); rebind it as
//! `[keys] toggle = "..."` (the settings page or Key Bindings), `"none"` to turn it off. It is read
//! with VIper's own hotkeys, so it costs nothing extra.
//!
//! Nothing changes while the phone or C4 is in the player's hand, during a cutscene, or while a mod
//! menu is open (checked when a hold starts and when it completes).
//!
//! Cost: every [`POLL_MS`], a few reads of the game's own pad devices (the pads as the game holds
//! them: an Xbox pad or LARP's native DualSense alike); no XInput polling, no per-frame work. The
//! phone / C4 / cutscene checks run twice per hold (its start and end), never in between. The
//! wardrobe catalog and the weapon list are read once (the first press, the first hold with a
//! weapon in hand), and only a few hundred hashes are kept.
//!
//! Settings (`[mod]`):
//! * `pad = false`: don't read D-pad left from the game's pad devices.
//! * `pad_button`: which D-pad button toggles (`Up`, `Down`, `Left`, `Right`); default `Left`.
//! * `hold_ms`: how long the button is held to toggle (default 400; 0 = on press).
//! * `controls`: game control names (`INPUT_*`, comma separated) that toggle as well (held the
//!   same way); none by default (`INPUT_DETONATE` is D-pad *right* in 1.0.2.1).
//! * `companion = false`: leave the companion's mask alone.
//! * `messages = false`: no help text when there is nothing to take off or put back.
//! * `anim = false`: no animation (on foot the player otherwise plays the game's own mask /
//!   bandana item-interaction clip, right hand; in a vehicle the change is always instant).
//! * `swap_on` / `swap_off`: how far into the clip (0..1) the piece appears / disappears
//!   (defaults 0.2 / 0.42), to match the hand reaching the face; the change follows the clip's
//!   own position, so a slow frame doesn't make it late.
//! * `anim_filter`: the bone filter (name or `0x` hash) that keeps the clip on the upper body;
//!   default `BONEMASK_HEAD_NECK_AND_R_ARM` (FILTERS.md lists the game's filters). `anim_filter = 0`
//!   plays the whole body, and then a press while moving changes instantly (`moving_instant =
//!   false` plays the whole-body clip anyway).
//! * `trace = true`: logs whether the clip is still playing at a few moments after each press.
//!
//! The mod has no menu (it exports `VIPER_NO_MENU`): a launcher that reads it gives it no menu key.

#![no_std]

extern crate alloc;

mod anim;
mod catalog;
mod dress;
mod guard;

use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::fmt::Write as _;

use viper::appearance::{Item, Outfit};
use viper::controls::{self, Control};
use viper::pad::{self, PadButton};
use viper::{Chord, Flow, Game, Key, Mod, Ped, Result, ScriptHandle};

viper::register!(register);
// No menu: the launcher gives the mod no menu key (none of F5-F12) and lists no menu row.
// (What `viper::no_menu!()` expands to; written out until the SDK this mod is pinned to has it.)
#[unsafe(no_mangle)]
pub static VIPER_NO_MENU: u8 = 1;

/// How often the mod looks at the toggle control.
const POLL_MS: u64 = 50;
/// Store key prefix: the face covering the mod last took off a character, `mask.<model hash>`,
/// `hash:variant` in hex, comma separated. (The old shared key `mask` is no longer read: it put one
/// character's mask on the other.)
const STORE_PREFIX: &str = "mask.";
/// How long the button is held by default (a tap is the game's C4 detonate).
const DEFAULT_HOLD_MS: u64 = 400;
/// The keyboard key's name in messages, when the player kept the default.
const DEFAULT_KEY: &str = "Ctrl+Shift+M";
/// How long a clip set may take to stream in before the change goes ahead without it.
const ANIM_LOAD_TIMEOUT_MS: u64 = 2500;
// The clip set stays loaded once requested (one small clip set): reloading it after an idle
// release took over 2.5 s once (12-27) and that press went without the clip.

/// Jason's and Lucia's ped models.
const JASON: u64 = 0xFBF1_DAE4_1545_B75D;
const LUCIA: u64 = 0x6B13_B6B4_3F95_9856;
/// How far away the companion may be and still follow the player's mask.
const COMPANION_RADIUS: f32 = 40.0;

/// The on-foot animation's settings.
#[derive(Clone, Copy, Default)]
struct AnimSettings {
    /// How far into the clip (0..1) the mask goes on.
    swap_on: f32,
    /// How far into the clip it comes off.
    swap_off: f32,
    /// Opt-in: log whether the clip is still playing at a few moments after a press.
    trace: bool,
    /// Bone filter (0: whole body).
    filter: u32,
    /// Without a filter, change instantly while the player moves faster than this (m/s): a
    /// whole-body clip makes a walking player glide, and stops them at its end.
    moving_speed: Option<f32>,
}

/// The clip's animation flags: 0 is the only value traced to keep the clip running in 1.0.2.1
/// (1, 2, 8, 16 and 48 all end it on its first frame, so VI's bits differ from GTA V's).
const ANIM_FLAGS: u64 = 0;
/// When the trace looks, in ms after the clip starts.
const TRACE_AT_MS: [u64; 8] = [0, 100, 300, 500, 800, 1200, 1800, 2600];
/// Blend in / out, in seconds (VI reads them as times, not GTA V's speeds: 8 faded the clip in
/// over 8 s, and a positive 4 or 8 blend-out ended it at once).
const BLEND_IN_S: f32 = 0.125;
const BLEND_OUT_S: f32 = -0.125;
/// The longest the change waits for the clip to reach its swap point.
const SWAP_WAIT_MS: u64 = 3000;
/// Before this, a clip not (yet) reported playing doesn't count as ended.
const SWAP_GRACE_MS: u64 = 250;
/// Above this speed (m/s) the player counts as moving.
const MOVING_SPEED: f32 = 0.5;
/// The default bone filter: head, neck and the right arm (the clip's hand), so the legs, spine and
/// left arm keep walking. Tried walking 12-27: this and `BONEMASK_HEAD_NECK_AND_ARMS` were clean
/// (this one keeps the left arm swinging); `UpperbodyFeathered_filter` / `BONEMASK_UPPERONLY`
/// broke the walk, `BONEMASK_SPINE_FEATHERED` left the arm still. FILTERS.md lists the names.
const DEFAULT_FILTER: &str = "BONEMASK_HEAD_NECK_AND_R_ARM";
/// How fast the clip's position moves when it can't be measured yet (per ms; the clip is ~1.33 s).
const DEFAULT_RATE_PER_MS: f32 = 0.00075;
/// After a direct put-on, when the outfit is released and the result checked.
const PUT_ON_CHECK_MS: u64 = 1500;

struct State {
    pad: Option<PadButton>,
    controls: Vec<Control>,
    messages: bool,
    /// How the help text names the controls ("hold D-pad left or press Ctrl+Shift+M").
    how: String,
    companion: bool,
    hold_ms: u64,
    /// When the current hold started (`None`: the button is up).
    down_since: Option<u64>,
    /// This hold has toggled already, or was ignored (it stays so until the button comes up).
    hold_done: bool,
    /// A change of clothes is in flight (presses wait for it).
    busy: bool,
    /// Face-covering pieces `(hash, kind)`, sorted by hash; read on the first press.
    face: Option<Vec<(u32, u32)>>,
    /// C4-like weapons, sorted; read on the first hold.
    c4: Option<Vec<u32>>,
    /// The on-foot animation (`None`: off).
    anim: Option<AnimSettings>,
    /// The changes waiting for the animation (the player's first).
    plan: Vec<Change>,
}

/// A 0..1 clip position setting.
fn phase_setting(m: &Mod, key: &str, default: f32) -> f32 {
    m.setting(key).and_then(|v| v.trim().parse::<f32>().ok()).filter(|v| (0.0..=1.0).contains(v)).unwrap_or(default)
}

fn register(m: &mut Mod) {
    m.author("cixxwastaken")
        .description("Hold D-pad left or press Ctrl+Shift+M to take the mask or bandana off and put it back on");

    let names: String = m.setting("controls").unwrap_or("").into();
    let controls: Vec<Control> = names
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(Control::named)
        .collect();
    let messages = m.setting_bool("messages").unwrap_or(true);
    let companion = m.setting_bool("companion").unwrap_or(true);
    let hold_ms = m.setting_u64("hold_ms").unwrap_or(DEFAULT_HOLD_MS);
    let button = match m.setting("pad_button").map(str::trim) {
        Some(b) if b.eq_ignore_ascii_case("up") => PadButton::Up,
        Some(b) if b.eq_ignore_ascii_case("down") => PadButton::Down,
        Some(b) if b.eq_ignore_ascii_case("right") => PadButton::Right,
        _ => PadButton::Left,
    };
    let use_pad = m.setting_bool("pad").unwrap_or(true);
    let pad_button = use_pad.then_some(button);

    // The player's keyboard key ("none": no key).
    let key: String = match m.key_setting("toggle").map(str::trim) {
        None => DEFAULT_KEY.into(),
        Some(k) if k.is_empty() || k.eq_ignore_ascii_case("none") => String::new(),
        Some(k) => k.into(),
    };
    let how = match (pad_button, key.is_empty()) {
        (Some(b), false) => format!("hold D-pad {} or press {key}", pad_name(b)),
        (Some(b), true) => format!("hold D-pad {}", pad_name(b)),
        (None, false) => format!("press {key}"),
        (None, true) => String::from("use the toggle"),
    };

    let anim = m.setting_bool("anim").unwrap_or(true).then(|| AnimSettings {
        swap_on: phase_setting(m, "swap_on", 0.2),
        swap_off: phase_setting(m, "swap_off", 0.42),
        trace: m.setting_bool("trace").unwrap_or(false),
        filter: anim::hash_setting(m.setting("anim_filter").unwrap_or(DEFAULT_FILTER)),
        moving_speed: m.setting_bool("moving_instant").unwrap_or(true).then_some(MOVING_SPEED),
    });

    let st = Rc::new(RefCell::new(State {
        pad: pad_button,
        controls,
        messages,
        how,
        companion,
        hold_ms,
        down_since: None,
        hold_done: false,
        busy: false,
        face: None,
        c4: None,
        anim,
        plan: Vec::new(),
    }));

    let s = st.clone();
    m.action("toggle", Chord::new(Key::M).ctrl().shift(), move |g| {
        if let Some(why) = blocked(g, &s) {
            viper::log!("mask toggle: ignored ({why})");
            return Ok(());
        }
        toggle(g, &s)
    });

    let s = st.clone();
    m.on_start(move |g| {
        let seen = if pad::read_game_devices().is_some() { "connected" } else { "none connected yet" };
        viper::log!("mask toggle: pad={use_pad} button={button:?} hold={hold_ms} ms ({seen}) key={} controls={names} companion={companion}", s.borrow().how);
        if !use_pad && s.borrow().controls.is_empty() {
            return Ok(());
        }
        let s = s.clone();
        g.every(POLL_MS, move |g| {
            poll(g, &s);
            Ok(Flow::Continue)
        });
        Ok(())
    });
}

/// Every [`POLL_MS`]: holding the toggle control for `hold_ms` toggles, once per hold.
fn poll(g: &Game<'_>, st: &Rc<RefCell<State>>) {
    let down = {
        let s = st.borrow();
        s.pad.is_some_and(|b| pad::read_game_devices().is_some_and(|p| p.is_button_down(b)))
            || s.controls.iter().any(|c| controls::pressed(g, *c))
    };
    let now = viper_rt::sys::now_ms();
    let (since, started) = {
        let mut s = st.borrow_mut();
        if !down {
            s.down_since = None;
            s.hold_done = false;
            return;
        }
        if s.hold_done {
            return;
        }
        match s.down_since {
            Some(t) => (t, false),
            None => {
                s.down_since = Some(now);
                (now, true)
            }
        }
    };
    let due = now.saturating_sub(since) >= st.borrow().hold_ms;
    // Between the two ends of a hold only the pad is read: the checks below run when the hold
    // starts (the phone reads the D-pad itself) and when it completes.
    if !started && !due {
        return;
    }
    if let Some(why) = blocked(g, st) {
        st.borrow_mut().hold_done = true;
        viper::log!("mask toggle: hold ignored ({why})");
        return;
    }
    if !due {
        return;
    }
    st.borrow_mut().hold_done = true;
    if let Err(e) = toggle(g, st) {
        viper::log!("mask toggle: {e}");
    }
}

/// Why a press mustn't change the mask now, if it mustn't.
fn blocked(g: &Game<'_>, st: &Rc<RefCell<State>>) -> Option<&'static str> {
    if viper::host::any_menu_blocking() {
        return Some("a mod menu is open");
    }
    if g.cutscene_active() {
        return Some("cutscene");
    }
    let me = g.player().ok()?;
    if guard::holding_phone(me.entity().address()) == Some(true) {
        return Some("the phone is out");
    }
    if let Ok(Some(w)) = me.weapon_in_hand() {
        if st.borrow().c4.is_none() {
            let list = guard::c4_weapons(g);
            st.borrow_mut().c4 = Some(list);
        }
        if st.borrow().c4.as_deref().is_some_and(|c| c.binary_search(&w.hash()).is_ok()) {
            return Some("C4 in hand");
        }
    }
    None
}

fn say(g: &Game<'_>, st: &Rc<RefCell<State>>, text: &str) {
    if st.borrow().messages {
        let _ = g.help_text(text, 2000);
    }
}

/// What a press does to one ped.
enum Kind {
    /// Take these face pieces off.
    TakeOff(Vec<Item>),
    /// Put these back on.
    PutOn(Vec<Item>),
}

/// One ped's change of clothes.
struct Change {
    ped: ScriptHandle,
    /// The store key of the ped's character.
    key: String,
    kind: Kind,
    /// The put-on outfit, streaming in while the clip plays.
    prepared: Option<Outfit>,
    /// The player's (its end frees the next press); the companion's otherwise.
    main: bool,
}

fn store_key(ped: &Ped<'_>) -> Result<String> {
    Ok(format!("{STORE_PREFIX}{:016x}", ped.model()?.hash()))
}

/// The face-covering pieces the ped wears.
fn worn_face(g: &Game<'_>, st: &Rc<RefCell<State>>, ped: &Ped<'_>) -> Result<Vec<Item>> {
    let outfit = Outfit::of(g, ped)?;
    let items = outfit.items(g);
    outfit.release(g);
    let s = st.borrow();
    Ok(items.into_iter().filter(|i| kind_of(&s, i.hash).is_some()).collect())
}

fn saved(g: &Game<'_>, key: &str) -> Vec<Item> {
    g.store().get(key).map(|s| decode(&s)).unwrap_or_default()
}

/// The other protagonist, if the player is Jason or Lucia and they are near.
fn find_companion<'g>(g: &'g Game<'_>, me: &Ped<'_>) -> Option<Ped<'g>> {
    let other = match me.model().ok()?.hash() {
        JASON => LUCIA,
        LUCIA => JASON,
        _ => return None,
    };
    g.nearby_peds(COMPANION_RADIUS).ok()?.into_iter().find(|p| p.model().is_ok_and(|m| m.hash() == other))
}

fn toggle(g: &Game<'_>, st: &Rc<RefCell<State>>) -> Result<()> {
    if st.borrow().busy {
        return Ok(());
    }
    if st.borrow().face.is_none() {
        let face = catalog::face_pieces();
        match &face {
            Some(f) => viper::log!("mask toggle: {} face-covering pieces in the catalog", f.len()),
            None => {
                viper::log!("mask toggle: the wardrobe catalog can't be read (not loaded yet, or another game build)");
                say(g, st, "Mask Toggle: the wardrobe isn't ready yet.");
                return Ok(());
            }
        }
        st.borrow_mut().face = face;
    }

    let me = g.player()?;
    let key = store_key(&me)?;
    let worn = worn_face(g, st, &me)?;
    let kind = if !worn.is_empty() {
        Kind::TakeOff(worn)
    } else {
        let items = saved(g, &key);
        if items.is_empty() {
            let text = format!("No mask saved for this character yet: wear one, then {} to take it off. It's remembered.", st.borrow().how);
            say(g, st, &text);
            return Ok(());
        }
        Kind::PutOn(items)
    };
    let equip = matches!(kind, Kind::PutOn(_));
    let mut changes = Vec::new();
    changes.push(Change { ped: me.entity().handle()?, key, kind, prepared: None, main: true });

    // The companion follows: off with the player's, or on (their own saved one). The game's own
    // sync may already have done it; the change is checked again when it happens.
    if st.borrow().companion {
        if let Some(c) = find_companion(g, &me) {
            let ckey = store_key(&c)?;
            let cworn = worn_face(g, st, &c).unwrap_or_default();
            if !cworn.is_empty() {
                // Kept current, so their mask can go back on later.
                let _ = g.store().set(&ckey, encode(&cworn));
            }
            let ckind = match (equip, cworn.is_empty()) {
                (false, false) => Some(Kind::TakeOff(cworn)),
                (true, true) => Some(saved(g, &ckey)).filter(|v| !v.is_empty()).map(Kind::PutOn),
                _ => None,
            };
            if let Some(kind) = ckind {
                changes.push(Change { ped: c.entity().handle()?, key: ckey, kind, prepared: None, main: false });
            }
        }
    }

    let anim = st.borrow().anim;
    if anim.is_none() || me.vehicle()?.is_some() {
        return execute_all(g, st, changes);
    }
    let anim = anim.unwrap_or_default();
    // Moving without an upper-body filter: no clip (it would make the player glide).
    if anim.filter == 0 {
        if let Some(limit) = anim.moving_speed {
            if me.entity().speed().unwrap_or(0.0) > limit {
                return execute_all(g, st, changes);
            }
        }
    }
    // Each ped's clip: a mask among the pieces, the from-the-hip clip; bandanas and wraps, the
    // from-the-neck one.
    let mut clips = Vec::new();
    for c in &changes {
        let items = match &c.kind {
            Kind::TakeOff(i) | Kind::PutOn(i) => i,
        };
        let style = {
            let s = st.borrow();
            if items.iter().any(|i| kind_of(&s, i.hash) == Some(catalog::KIND_MASKS)) {
                anim::Style::Mask
            } else {
                anim::Style::Neck
            }
        };
        let found = style.find(g).filter(|(dict, name)| match anim::request(g, *dict) {
            Ok(_) => true,
            Err(e) => {
                viper::log!("mask toggle: clip set {name} can't be streamed ({e})");
                false
            }
        });
        if found.is_none() && c.main {
            viper::log!("mask toggle: no {style:?} clip set; changing without the animation");
        }
        clips.push(found);
    }
    let Some((dict, name)) = clips[0] else {
        return execute_all(g, st, changes);
    };
    // Putting on: stream the outfits in now, so the swap can dress them at once.
    for c in &mut changes {
        if let Kind::PutOn(items) = &c.kind {
            let Some(ped) = g.ped_from_handle(c.ped) else { continue };
            c.prepared = match build_put_on(g, &ped, items) {
                Ok(o) if dress::request(o) => Some(o),
                Ok(o) => {
                    o.release(g);
                    None
                }
                Err(e) => {
                    viper::log!("mask toggle: can't prepare the outfit: {e}");
                    None
                }
            };
        }
    }
    let ped = changes[0].ped;
    let companion_clip = changes.get(1).map(|c| (c.ped, clips.get(1).copied().flatten()));
    {
        let mut s = st.borrow_mut();
        s.busy = true;
        s.plan = changes;
    }
    // Secondary: the clip plays over the player's movement (on the primary task tree the player's
    // own task ends it at once).
    let variant = anim::Variant { flags: ANIM_FLAGS, secondary: true, extra: 0, duration: -1, blend_in: BLEND_IN_S, blend_out: BLEND_OUT_S, filter: anim.filter };
    let s = st.clone();
    g.when(ANIM_LOAD_TIMEOUT_MS, move |g| anim::loaded(g, dict), move |g, loaded| {
        let clip = if equip { "equip" } else { "unequip" };
        let (d, c) = (dict.hash() as u32, anim::clip(equip));
        let target = if equip { anim.swap_on } else { anim.swap_off };
        let played = if !loaded {
            viper::log!("mask toggle: clip set {name} didn't load in {ANIM_LOAD_TIMEOUT_MS} ms; changing without it");
            false
        } else if anim::play(g, ped, d, c, variant) {
            viper::log!("mask toggle: playing {name} / {clip} ({variant:?})");
            if anim.trace {
                for at in TRACE_AT_MS {
                    g.after(at, move |g| {
                        let (playing, phase) = anim::status(g, ped, d, c);
                        viper::log!("mask toggle: trace +{at} ms (swap at phase {target}): playing={playing:?} phase={phase:?}");
                        Ok(())
                    });
                }
            }
            true
        } else {
            viper::log!("mask toggle: the game has no TASK_PLAY_ANIM handler");
            false
        };
        // The companion plays their clip too, on foot, if its clip set is in (it stays loaded once
        // requested, so from the second press on it is).
        if played {
            if let Some((cped, Some((cdict, _)))) = companion_clip {
                let on_foot = g.ped_from_handle(cped).is_some_and(|p| p.vehicle().is_ok_and(|v| v.is_none()));
                if on_foot && anim::loaded(g, cdict) {
                    anim::play(g, cped, cdict.hash() as u32, c, variant);
                }
            }
        }
        let s2 = s.clone();
        let swap = move |g: &Game<'_>| {
            // Taken in its own statement: `execute` borrows the state again.
            let plan = core::mem::take(&mut s2.borrow_mut().plan);
            if plan.is_empty() {
                s2.borrow_mut().busy = false;
                return;
            }
            if let Err(e) = execute_all(g, &s2, plan) {
                s2.borrow_mut().busy = false;
                viper::log!("mask toggle: {e}");
            }
        };
        if !played {
            g.after(0, move |g| {
                swap(g);
                Ok(())
            });
            return Ok(());
        }
        // The change follows the clip itself (the game's frame timing varies, a timer drifted by
        // up to half a second): once it reaches `target`, or ends.
        let started = viper_rt::sys::now_ms();
        let mut last: Option<(u64, f32)> = None;
        g.when(
            SWAP_WAIT_MS,
            move |g| {
                let now = viper_rt::sys::now_ms();
                let (playing, phase) = anim::status(g, ped, d, c);
                if playing != Some(true) {
                    return now.saturating_sub(started) >= SWAP_GRACE_MS;
                }
                let p = phase.unwrap_or(0.0);
                if p >= target {
                    return true;
                }
                // Mod code runs in bursts, up to ~half a second apart: change at the check closest
                // to the target, i.e. now if the next one (a gap like the last) would overshoot it
                // by more than this one falls short.
                let prev = last.replace((now, p));
                let Some((t0, p0)) = prev else { return false };
                let gap = now.saturating_sub(t0) as f32;
                if gap <= 0.0 {
                    return false;
                }
                let rate = if p > p0 { (p - p0) / gap } else { DEFAULT_RATE_PER_MS };
                p + rate * gap - target > target - p
            },
            move |g, _| {
                if equip {
                    let (_, phase) = anim::status(g, ped, d, c);
                    viper::log!("mask toggle: putting on at clip position {:.2} (target {target})", phase.unwrap_or(0.0));
                }
                swap(g);
                Ok(())
            },
        );
        Ok(())
    });
    Ok(())
}

fn pad_name(b: PadButton) -> &'static str {
    match b {
        PadButton::Up => "up",
        PadButton::Down => "down",
        PadButton::Right => "right",
        _ => "left",
    }
}

fn kind_of(s: &State, hash: u32) -> Option<u32> {
    let face = s.face.as_deref()?;
    face.binary_search_by_key(&hash, |p| p.0).ok().map(|i| face[i].1)
}

/// Makes every change now: the player's error is returned, the companion's only logged.
fn execute_all(g: &Game<'_>, st: &Rc<RefCell<State>>, changes: Vec<Change>) -> Result<()> {
    let mut first = Ok(());
    for c in changes {
        let main = c.main;
        if let Err(e) = execute(g, st, c) {
            if main {
                st.borrow_mut().busy = false;
                first = Err(e);
            } else {
                viper::log!("mask toggle: companion: {e}");
            }
        }
    }
    first
}

/// Changes one ped's clothes now.
///
/// Taking off strips the pieces straight off the ped (no outfit rebuild: rebuilding the whole
/// outfit item by item can fail on a piece the game won't add back). Putting on builds the outfit
/// from what the ped wears plus the saved pieces, leaving out any worn piece the game refuses.
fn execute(g: &Game<'_>, st: &Rc<RefCell<State>>, c: Change) -> Result<()> {
    let Change { ped: handle, key, kind, prepared, main } = c;
    let done = |st: &Rc<RefCell<State>>| {
        if main {
            st.borrow_mut().busy = false;
        }
    };
    let Some(ped) = g.ped_from_handle(handle) else {
        if let Some(o) = prepared {
            o.release(g);
        }
        done(st);
        return Ok(());
    };
    match kind {
        Kind::TakeOff(items) => {
            // The game's own sync may have taken some off already.
            let items: Vec<Item> = items.into_iter().filter(|i| ped.is_wearing(i.hash).unwrap_or(true)).collect();
            if items.is_empty() {
                done(st);
                return Ok(());
            }
            for i in &items {
                ped.take_off(i.hash)?;
            }
            g.store().set(&key, encode(&items))?;
            let still: Vec<u32> = items.iter().map(|i| i.hash).filter(|&h| ped.is_wearing(h).unwrap_or(false)).collect();
            if still.is_empty() {
                done(st);
                return Ok(());
            }
            // The game kept a piece on: take it off the slow way.
            let outfit = Outfit::of(g, &ped)?;
            for h in still {
                let _ = outfit.remove(g, h);
            }
            wear(g, st, handle, outfit, None, main)
        }
        Kind::PutOn(items) => {
            let Some(first) = items.first().map(|i| i.hash) else {
                if let Some(o) = prepared {
                    o.release(g);
                }
                done(st);
                return Ok(());
            };
            // The companion: the game's own sync may have put one on already.
            if !main && !worn_face(g, st, &ped).unwrap_or_default().is_empty() {
                if let Some(o) = prepared {
                    o.release(g);
                }
                return Ok(());
            }
            let Some(outfit) = prepared else {
                let outfit = build_put_on(g, &ped, &items)?;
                return wear(g, st, handle, outfit, Some(first), main);
            };
            if !(dress::loaded(outfit) && dress::apply_now(handle, outfit)) {
                // Not streamed in yet: VIper's own path waits for it.
                viper::log!("mask toggle: the mask wasn't streamed in yet; waiting for it");
                return wear(g, st, handle, outfit, Some(first), main);
            }
            let s = st.clone();
            g.after(PUT_ON_CHECK_MS, move |g| {
                outfit.release(g);
                if main {
                    s.borrow_mut().busy = false;
                }
                if let Some(p) = g.ped_from_handle(handle) {
                    if !p.is_wearing(first)? {
                        viper::log!("mask toggle: put back on failed (direct{})", if main { "" } else { ", companion" });
                        if main {
                            say(g, &s, "Couldn't put the mask back on.");
                        }
                    }
                }
                Ok(())
            });
            Ok(())
        }
    }
}

/// The outfit the ped wears now plus `items`, leaving out any worn piece the game refuses.
fn build_put_on(g: &Game<'_>, ped: &Ped<'_>, items: &[Item]) -> Result<Outfit> {
    let worn = {
        let o = Outfit::of(g, ped)?;
        let v = o.items(g);
        o.release(g);
        v
    };
    let outfit = Outfit::new(g)?;
    for i in worn {
        if let Err(e) = outfit.add(g, i) {
            viper::log!("mask toggle: left out worn piece {:08X}:{:08X}: {e}", i.hash, i.variant);
        }
    }
    for &i in items {
        if let Err(e) = outfit.add(g, i) {
            viper::log!("mask toggle: can't put {:08X} back on: {e}", i.hash);
        }
    }
    Ok(outfit)
}

/// Dresses the ped in `outfit` (released afterwards). `putting_on`: the piece being put on,
/// checked afterwards. `main`: the player's change (it frees the next press when done).
fn wear(g: &Game<'_>, st: &Rc<RefCell<State>>, handle: ScriptHandle, outfit: Outfit, putting_on: Option<u32>, main: bool) -> Result<()> {
    let Some(ped) = g.ped_from_handle(handle) else {
        outfit.release(g);
        if main {
            st.borrow_mut().busy = false;
        }
        return Ok(());
    };
    if main {
        st.borrow_mut().busy = true;
    }
    let s = st.clone();
    let r = outfit.apply(g, &ped, move |g, r| {
        outfit.release(g);
        if main {
            s.borrow_mut().busy = false;
        }
        let who = if main { "" } else { " (companion)" };
        if let Some(hash) = putting_on {
            // A hat the game swaps out makes `apply` report a mismatch: what counts is the mask.
            if !g.ped_from_handle(handle).is_some_and(|p| p.is_wearing(hash).unwrap_or(false)) {
                viper::log!("mask toggle: put back on failed{who}: {r:?}");
                if main {
                    say(g, &s, "Couldn't put the mask back on.");
                }
            }
        } else if let Err(e) = r {
            viper::log!("mask toggle: take off{who}: {e}");
        }
        Ok(())
    });
    if r.is_err() {
        outfit.release(g);
        if main {
            st.borrow_mut().busy = false;
        }
    }
    r
}

fn encode(items: &[Item]) -> String {
    let mut s = String::new();
    for (n, i) in items.iter().enumerate() {
        let _ = write!(s, "{}{:08x}:{:08x}", if n > 0 { "," } else { "" }, i.hash, i.variant);
    }
    s
}

fn decode(s: &str) -> Vec<Item> {
    s.split(',')
        .filter_map(|p| {
            let (h, v) = p.trim().split_once(':')?;
            Some(Item { hash: u32::from_str_radix(h, 16).ok()?, variant: u32::from_str_radix(v, 16).ok()? })
        })
        .collect()
}
