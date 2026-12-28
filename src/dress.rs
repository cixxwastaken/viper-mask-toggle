//! Putting the mask on without a wait at the swap: the outfit is streamed in at the press, and at
//! the swap the player is dressed from it at once.
//!
//! VIper's [`Outfit::apply`] streams and then dresses on later scheduler calls; mod code runs only
//! a few times a second, so that put the mask on up to half a second after the hand reached the
//! face. These are the same game commands it uses (VIper's verified command table), split so the
//! streaming happens during the clip.

use viper::appearance::Outfit;
use viper::ScriptHandle;
use viper_rt::command::{self as raw, Args};
use viper_rt::layout::game as cmd;

fn request_id(o: Outfit) -> [u64; 2] {
    let mut a = Args::new();
    a.u32(o.handle());
    // SAFETY: (u32 outfit) -> 12-byte request id in two slots.
    let r = unsafe { raw::call(&cmd::OUTFIT_REQUEST_ID, &a, 2) };
    [r.0[0], r.0[1] & 0xFFFF_FFFF]
}

/// Starts streaming the outfit's items in.
pub fn request(o: Outfit) -> bool {
    // SAFETY: inside the hook (only called from mod callbacks).
    unsafe { viper_rt::engine::outfit_request(o.handle()) }
}

pub fn loaded(o: Outfit) -> bool {
    let id = request_id(o);
    let mut a = Args::new();
    a.u64(id[0]).u64(id[1]);
    // SAFETY: (12-byte request id in two slots) -> bool.
    unsafe { raw::call(&cmd::OUTFIT_REQUEST_IS_LOADED, &a, 1) }.bool()
}

/// Dresses the ped in the streamed outfit; it changes over the next frames.
pub fn apply_now(ped: ScriptHandle, o: Outfit) -> bool {
    let id = request_id(o);
    let mut a = Args::new();
    a.handle(ped).u64(id[0]).u64(id[1]).bool(false);
    // SAFETY: (Handle ped, 12-byte request id in two slots, bool) -> bool.
    unsafe { raw::call(&cmd::PED_APPLY_OUTFIT_REQUEST, &a, 1) }.bool()
}
