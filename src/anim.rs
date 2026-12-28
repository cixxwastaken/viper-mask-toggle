//! The game's own item-interaction clips for masks and bandanas, played on the player's upper body.
//!
//! The clip set streams through VIper ([`Game::request_asset`]): the game's own
//! `REQUEST_ANIM_DICT` command may do nothing when called from a mod (no script owns the request).
//! The clip is played by hash ([`Game::call_by_hash`]): the handler is looked up in the running
//! game, so nothing here hardcodes a code address. `TASK_PLAY_ANIM` takes a parameter block; its
//! layout is the one VIper's paired-anim example verified for 1.0.2.1 (`CTaskScriptedAnimation`).

use viper::commands::Args;
use viper::{Asset, Game, ScriptHandle};
use viper_rt::hash::joaat;

const TASK_PLAY_ANIM: u64 = 0xB818_030E_885E_113A;
const IS_ENTITY_PLAYING_ANIM: u64 = 0x593B_6EB7_211B_62A3;
const GET_ENTITY_ANIM_CURRENT_TIME: u64 = 0x61D7_758C_9D8A_DFC7;

/// Which clip set fits the piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// A mask, taken from / put back at the hip.
    Mask,
    /// A bandana or face wrap, pulled up from / down to the neck.
    Neck,
}

impl Style {
    /// The clip sets that fit, best first (right hand; the left-hand and quick ones as fallbacks).
    fn candidates(self) -> &'static [&'static str] {
        match self {
            Style::Mask => &[
                "ambient@iteminteraction@clothing@rh@from_hip@mask",
                "ambient@iteminteraction@clothing@lh@from_hip@mask",
            ],
            Style::Neck => &[
                "ambient@iteminteraction@clothing@rh@from_neck@bandana",
                "ambient@iteminteraction@clothing@rh@from_neck@bandana@quick",
                "ambient@iteminteraction@clothing@lh@from_neck@bandana",
            ],
        }
    }

    /// The first clip set of this style the game has, with its name (for the log).
    pub fn find(self, g: &Game<'_>) -> Option<(Asset, &'static str)> {
        self.candidates()
            .iter()
            .map(|&n| (Asset::anim_dict(n), n))
            .find(|&(a, _)| g.asset_exists(a))
    }
}

pub fn clip(equip: bool) -> u32 {
    joaat(if equip { "equip" } else { "unequip" })
}

/// Asks the game to stream the clip set in, through VIper's streaming (works outside a script).
/// `Ok(true)` once loaded.
pub fn request(g: &Game<'_>, dict: Asset) -> viper::Result<bool> {
    g.request_asset(dict)
}

pub fn loaded(g: &Game<'_>, dict: Asset) -> bool {
    g.is_asset_loaded(dict).unwrap_or(false)
}

/// The parts of the parameter block that decide how the clip plays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Variant {
    /// Animation flags (+0x2C, u64; the task keeps bit 0 apart, likely "looping").
    pub flags: u64,
    /// Second flag set (+0x40) bit 0: the ped's secondary task tree.
    pub secondary: bool,
    /// +0x34 (u32); bit 0 makes the handler flag the player for an immediate update first.
    pub extra: u32,
    /// +0x28: duration in ms; -1 for the whole clip.
    pub duration: i32,
    /// +0x20 / +0x24: blend in / out (GTA V: speeds, 8 = an eighth of a second; unverified here).
    pub blend_in: f32,
    pub blend_out: f32,
    /// +0x1C: bone filter hash (0: whole body). An upper-body one lets the legs keep walking.
    pub filter: u32,
}

/// A filter (or other) hash from a setting: `0x...` hex, a name (hashed), or empty / `0` for none.
pub fn hash_setting(v: &str) -> u32 {
    let v = v.trim();
    if v.is_empty() || v == "0" {
        0
    } else if let Some(h) = v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
        u32::from_str_radix(h, 16).unwrap_or(0)
    } else {
        joaat(v)
    }
}

/// `TASK_PLAY_ANIM` parameter block (0x90 bytes; fields at the offsets the task's constructor reads).
#[repr(C, align(16))]
struct Params([u8; 0x90]);

impl Params {
    fn new(dict: u32, clip: u32, v: Variant) -> Self {
        let mut b = [0u8; 0x90];
        let mut put = |off: usize, bytes: &[u8]| b[off..off + bytes.len()].copy_from_slice(bytes);
        put(0x08, &dict.to_le_bytes());
        put(0x0C, &clip.to_le_bytes());
        put(0x10, &0.0f32.to_le_bytes()); // phase
        put(0x14, &1.0f32.to_le_bytes()); // rate
        put(0x18, &1.0f32.to_le_bytes()); // weight
        put(0x1C, &v.filter.to_le_bytes());
        put(0x20, &v.blend_in.to_le_bytes());
        put(0x24, &v.blend_out.to_le_bytes());
        put(0x28, &v.duration.to_le_bytes());
        put(0x2C, &v.flags.to_le_bytes());
        put(0x34, &v.extra.to_le_bytes());
        // A second 64-bit flag set (the task stores it as is). Bit 0: the handler gives the task to
        // the ped's secondary task tree (script task 0x98) instead of the primary one (0x97), so it
        // plays over the player's own movement; on the primary tree the player's task ends it
        // within a few frames (traced 12-27: playing at +0 ms, gone by +100 ms).
        put(0x40, &(v.secondary as u64).to_le_bytes());
        Params(b)
    }
}

/// Plays `clip` of `dict` (loaded) on the ped behind `ped`, with animation `flags`.
pub fn play(g: &Game<'_>, ped: ScriptHandle, dict: u32, clip: u32, v: Variant) -> bool {
    let p = Params::new(dict, clip, v);
    let mut a = Args::new();
    a.handle(ped).ptr(&p as *const Params);
    // SAFETY: (Handle ped, *const params) -> nothing; `p` outlives the call (the task copies it).
    unsafe { g.call_by_hash(TASK_PLAY_ANIM, &a, 0) }.is_some()
}

/// For the opt-in trace: whether the ped plays `clip` of `dict` (any task type), and its phase.
pub fn status(g: &Game<'_>, ped: ScriptHandle, dict: u32, clip: u32) -> (Option<bool>, Option<f32>) {
    let mut a = Args::new();
    a.handle(ped).u32(dict).u32(clip).i32(3);
    // SAFETY: (Entity, u32 dict, u32 clip, int type) -> bool.
    let playing = unsafe { g.call_by_hash(IS_ENTITY_PLAYING_ANIM, &a, 1) }.map(|r| r.bool());
    let mut a = Args::new();
    a.handle(ped).u32(dict).u32(clip);
    // SAFETY: (Entity, u32 dict, u32 clip) -> float.
    let phase = unsafe { g.call_by_hash(GET_ENTITY_ANIM_CURRENT_TIME, &a, 1) }.map(|r| r.f32());
    (playing, phase)
}
