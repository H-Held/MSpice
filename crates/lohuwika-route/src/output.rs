// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Write the routed board (R4): the original bytes unchanged, new `segment` and `via` items
//! inserted before the closing parenthesis of the file. UUIDs are derived from the content,
//! so equal routes give byte-identical files (R7).

use lohuwika_layout::sha256;

use crate::model::Problem;
use crate::smooth::{TrackOut, ViaOut};

/// mm with at most 6 decimals (KiCad's 1 nm), without trailing zeros.
pub fn mm(v: f64) -> String {
    let s = format!("{v:.6}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".to_owned()
    } else {
        s.to_owned()
    }
}

/// UUID (version 4 layout) from a hash of `seed`.
fn uuid(seed: &str) -> String {
    let h = sha256::hex(seed.as_bytes());
    let b = h.as_bytes();
    let s = |r: std::ops::Range<usize>| String::from_utf8_lossy(&b[r]).into_owned();
    let variant = ["8", "9", "a", "b"][usize::from(b[16] % 4)];
    format!(
        "{}-{}-4{}-{}{}-{}",
        s(0..8),
        s(8..12),
        s(13..16),
        variant,
        s(17..20),
        s(20..32)
    )
}

/// Escape a net name for a quoted KiCad string.
fn quote(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// The board text with tracks and vias added. `seed`: board hash, makes UUIDs unique per board.
pub fn write(
    original: &[u8],
    p: &Problem,
    tracks: &[TrackOut],
    vias: &[ViaOut],
    seed: &str,
) -> Vec<u8> {
    let cut = original
        .iter()
        .rposition(|&b| b == b')')
        .unwrap_or(original.len());
    let mut add = String::new();
    let first = p.layers.first().map_or("F.Cu", |l| l.name.as_str());
    let last = p.layers.last().map_or("B.Cu", |l| l.name.as_str());
    for (k, t) in tracks.iter().enumerate() {
        let body = format!(
            "\t(segment\n\t\t(start {} {})\n\t\t(end {} {})\n\t\t(width {})\n\t\t(layer {})\n\t\t(net {})\n",
            mm(t.a.0),
            mm(t.a.1),
            mm(t.b.0),
            mm(t.b.1),
            mm(t.width),
            quote(&p.layers[t.layer].name),
            quote(&p.nets[t.net].name)
        );
        let id = uuid(&format!("{seed}:segment:{k}:{body}"));
        add.push_str(&body);
        add.push_str(&format!("\t\t(uuid \"{id}\")\n\t)\n"));
    }
    for (k, v) in vias.iter().enumerate() {
        let body = format!(
            "\t(via\n\t\t(at {} {})\n\t\t(size {})\n\t\t(drill {})\n\t\t(layers {} {})\n\t\t(net {})\n",
            mm(v.at.0),
            mm(v.at.1),
            mm(v.size),
            mm(v.drill),
            quote(first),
            quote(last),
            quote(&p.nets[v.net].name)
        );
        let id = uuid(&format!("{seed}:via:{k}:{body}"));
        add.push_str(&body);
        add.push_str(&format!("\t\t(uuid \"{id}\")\n\t)\n"));
    }
    let mut out = Vec::with_capacity(original.len() + add.len());
    out.extend_from_slice(&original[..cut]);
    out.extend_from_slice(add.as_bytes());
    out.extend_from_slice(&original[cut..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_uuids() {
        assert_eq!(mm(0.1 * 3.0), "0.3");
        assert_eq!(mm(12.0), "12");
        assert_eq!(mm(-0.0000001), "0");
        assert_eq!(mm(1.2345678), "1.234568");
        let u = uuid("x");
        assert_eq!(u.len(), 36);
        assert_eq!(&u[14..15], "4");
        assert_eq!(u, uuid("x"));
        assert_ne!(u, uuid("y"));
        assert_eq!(quote("a\"b\\"), "\"a\\\"b\\\\\"");
    }
}
