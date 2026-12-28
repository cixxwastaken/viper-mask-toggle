//! Which clothing pieces cover the face: read once from the game's wardrobe catalog.
//!
//! Each catalog piece names a `kind` (masks, bandanas, ...) directly or through its parent piece.
//! The table and offsets are the ones Better Outfit Layers / Appearance Menu use (game 1.0.2.1);
//! the code site that loads the table is checked first, so another game build reads as "no
//! catalog" instead of garbage.

use alloc::vec::Vec;

use viper_rt::engine::rd;
use viper_rt::link::game_addr;
use viper_rt::sys;

const PIECES_GLOBAL: u32 = 0x0AB5_66C0;
const PIECES_SITE: u32 = 0x041A_8CA2;
const PIECES_SITE_BYTES: [u8; 7] = [0x48, 0x8b, 0x0d, 0x67, 0x60, 0x85, 0x05];
const PIECE_SIZE: usize = 0x58;
const PIECE_PARENT: usize = 0x04;
const PIECE_KIND: usize = 0x18;

/// Piece kind: masks.
pub const KIND_MASKS: u32 = 0x7505_EF42;
/// Piece kinds that cover the face.
pub const FACE_KINDS: [u32; 3] = [
    KIND_MASKS,
    0xB8F8_D0AE, // bandanas
    0xBF71_8B3A, // wraps (face wraps)
];

/// Reads game memory only where the OS says it is committed and readable.
#[derive(Default)]
struct SafeMem {
    lo: usize,
    hi: usize,
}

impl SafeMem {
    fn ok(&mut self, at: usize, len: usize) -> bool {
        if !(0x1_0000..0x7FFF_FFFE_0000).contains(&at) {
            return false;
        }
        let end = at + len;
        let mut p = at;
        while p < end {
            if !(self.lo..self.hi).contains(&p) {
                match sys::query(p) {
                    Some(r) if r.readable() => (self.lo, self.hi) = (r.base, r.base + r.size),
                    _ => return false,
                }
            }
            if self.hi <= p {
                return false;
            }
            p = self.hi;
        }
        true
    }

    fn get<T: Copy>(&mut self, at: usize) -> Option<T> {
        // SAFETY: the range was checked committed and readable just above.
        self.ok(at, core::mem::size_of::<T>()).then(|| unsafe { rd(at) })
    }
}

/// Every face-covering piece as `(hash, kind)`, sorted by hash; `None` while the catalog isn't
/// loaded (or on another game build). One pass over the table: call it once and keep the result.
pub fn face_pieces() -> Option<Vec<(u32, u32)>> {
    let mut m = SafeMem::default();
    if m.get::<[u8; 7]>(game_addr(PIECES_SITE))? != PIECES_SITE_BYTES {
        return None;
    }
    let t = m.get::<usize>(game_addr(PIECES_GLOBAL))?;
    if m.get::<u8>(t + 0x28) != Some(1) {
        return None;
    }
    let records = m.get::<usize>(t + 0x10)?;
    let groups = m.get::<usize>(t + 0x20)?;
    let n = (m.get::<u32>(t + 0x18)? & 0x0FFF_FFFF) as usize;
    if !n.is_power_of_two() || n > 0x1_0000 {
        return None;
    }

    // (hash, parent, kind) of every piece, sorted by hash for the parent lookups.
    let mut recs: Vec<(u32, u32, u32)> = Vec::new();
    for g in 0..n {
        let base = groups + g * 0xD0;
        let Some(ctrl) = m.get::<[u8; 16]>(base) else { break };
        for (i, c) in ctrl.iter().enumerate() {
            if *c >= 0x80 {
                continue; // empty slot
            }
            let Some([hash, index]) = m.get::<[u32; 2]>(base + 0x10 + 12 * i) else { continue };
            let rec = records + index as usize * PIECE_SIZE;
            if (index as usize) < n * 16 && m.get::<u32>(rec) == Some(hash) {
                let parent = m.get::<u32>(rec + PIECE_PARENT).unwrap_or(0);
                let kind = m.get::<u32>(rec + PIECE_KIND).unwrap_or(0);
                recs.push((hash, parent, kind));
            }
        }
    }
    if recs.is_empty() {
        return None;
    }
    recs.sort_unstable_by_key(|r| r.0);
    recs.dedup_by_key(|r| r.0);

    let find = |h: u32| recs.binary_search_by_key(&h, |r| r.0).ok().map(|i| recs[i]);
    let kind_of = |mut r: (u32, u32, u32)| {
        for _ in 0..8 {
            if r.2 != 0 {
                return r.2;
            }
            match (r.1 != 0).then(|| find(r.1)).flatten() {
                Some(p) => r = p,
                None => break,
            }
        }
        0
    };
    let mut face: Vec<(u32, u32)> =
        recs.iter().map(|r| (r.0, kind_of(*r))).filter(|(_, k)| FACE_KINDS.contains(k)).collect();
    face.shrink_to_fit();
    Some(face) // already sorted: `recs` is
}
