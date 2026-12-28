//! When a press must not change the mask: the phone is in the player's hand, or C4 is.
//!
//! Both are read only while the toggle button is held (a few reads per poll), never every frame.

use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU8, Ordering};

use viper::Game;
use viper_rt::layout::Site;
use viper_rt::link;

/// `bool Ped_IsHoldingPhone(u32 ped_id)`: whether the ped's phone task or `phone` prop slot is
/// active (1.0.2.1; the same site as VIper's `PED_IS_HOLDING_PHONE`, kept here so the mod builds
/// against any SDK). Its bytes are checked before the first call.
const PED_IS_HOLDING_PHONE: Site = Site {
    name: "PED_IS_HOLDING_PHONE",
    rva: 0x00FC_DF70,
    bytes: &[0x56, 0x57, 0x48, 0x83, 0xec, 0x28, 0x81, 0xf9, 0xff, 0xff, 0x01, 0x00, 0x0f, 0x84, 0x83, 0x00],
};

/// 0: not checked yet, 1: the game's bytes match, 2: they don't (another build).
static PHONE_FN: AtomicU8 = AtomicU8::new(0);

fn phone_fn_ok() -> bool {
    if !link::is_linked() {
        return false;
    }
    match PHONE_FN.load(Ordering::Relaxed) {
        1 => true,
        2 => false,
        _ => {
            let s = PED_IS_HOLDING_PHONE;
            // SAFETY: inside the game image (an RVA of the supported build, a few bytes).
            let ok = s.is_known()
                && unsafe { core::slice::from_raw_parts(link::game_addr(s.rva) as *const u8, s.bytes.len()) } == s.bytes;
            PHONE_FN.store(if ok { 1 } else { 2 }, Ordering::Relaxed);
            if !ok {
                viper::log!("mask toggle: this game build has no phone check; presses aren't blocked while the phone is out");
            }
            ok
        }
    }
}

/// Whether the ped at `ped` (its address) holds the phone, by the game's own check (the ped's
/// phone task or the `phone` prop slot). `None` when this build doesn't have the function.
pub fn holding_phone(ped: usize) -> Option<bool> {
    if ped == 0 || !phone_fn_ok() {
        return None;
    }
    // SAFETY: `ped` is the live player ped; the function takes its ECS id (`+0x9C`, the id the
    // function itself reads from peds) and only looks it up in the ped pool. Bytes checked above.
    unsafe {
        let id = viper_rt::engine::entity_id(ped);
        let f: extern "C" fn(u32) -> u8 = core::mem::transmute(link::game_addr(PED_IS_HOLDING_PHONE.rva));
        Some(f(id) != 0)
    }
}

/// The game's C4-like weapons (remote explosives), by hash, sorted; read once from its weapon list.
pub fn c4_weapons(game: &Game<'_>) -> Vec<u32> {
    const NAMES: [&str; 5] = ["c4", "sticky", "remote", "satchel", "detonat"];
    let all = game.weapons();
    let mut out: Vec<u32> = Vec::new();
    let mut names = String::new();
    for w in &all {
        let n = w.name.to_lowercase();
        if NAMES.iter().any(|k| n.contains(k)) {
            out.push(w.weapon.hash());
            if !names.is_empty() {
                names.push_str(", ");
            }
            names.push_str(&w.name);
        }
    }
    if out.is_empty() {
        // No name matched (another language, or other names): every thrown weapon counts.
        for w in all.iter().filter(|w| w.group == "Thrown") {
            out.push(w.weapon.hash());
            if !names.is_empty() {
                names.push_str(", ");
            }
            names.push_str(&w.name);
        }
        viper::log!("mask toggle: no C4 by name; holding any thrown weapon blocks the toggle ({names})");
    } else {
        viper::log!("mask toggle: holding these blocks the toggle: {names}");
    }
    out.sort_unstable();
    out.dedup();
    out
}
