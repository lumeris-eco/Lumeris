//! Capture field HUD packets: the in-field info window of story fields (and Ancient Ark captures). The client holds
//! every text: the window title is the capture row, each objective an objective-table row, each talk a talk-table
//! row; the server sends ids and counters. Lists carry a u8 count, capped so it equals the entries written.

/// Builds a packet: opcode, then `body`.
fn pkt(op: u16, body: &[u8]) -> Vec<u8> {
    let mut d = op.to_be_bytes().to_vec();
    d.extend_from_slice(body);
    d
}

/// A u8 count, then each u32 of `v` (at most `max`).
fn u32s(d: &mut Vec<u8>, v: &[u32], max: usize) {
    let v = &v[..v.len().min(max)];
    d.push(v.len() as u8);
    for x in v {
        d.extend_from_slice(&x.to_be_bytes());
    }
}

/// A u8 count, then each byte of `v` (at most `max`).
fn bytes(d: &mut Vec<u8>, v: &[u8], max: usize) {
    let v = &v[..v.len().min(max)];
    d.push(v.len() as u8);
    d.extend_from_slice(v);
}

/// Opens the info window (0x1CBD) for capture row `capture`: `seconds` left (the client counts down), field
/// `points`, and no member roster.
pub fn hud_start(capture: u32, seconds: u32, points: u32) -> Vec<u8> {
    let mut d = Vec::new();
    for v in [capture, seconds, points] {
        d.extend_from_slice(&v.to_be_bytes());
    }
    u32s(&mut d, &[], 9);
    for max in [9, 9, 3, 3, 3] {
        bytes(&mut d, &[], max);
    }
    pkt(0x1CBD, &d)
}

/// Adds or updates objective `gimmick` in list `list` (0 = major, 1 = medium) (0x1CC2). `done` marks it cleared.
/// `kills` = (left, total) shows the enemy counter; `countdown` = seconds shows a countdown.
pub fn objective(
    list: u8,
    gimmick: u32,
    done: bool,
    kills: Option<(u32, u32)>,
    countdown: Option<u32>,
) -> Vec<u8> {
    let mut flags = 0u32;
    let mut vals = Vec::new();
    if let Some((left, total)) = kills {
        flags |= 1;
        vals.extend([left, total]);
    }
    if let Some(s) = countdown {
        flags |= 2;
        vals.push(s);
    }
    let mut d = vec![list];
    d.extend_from_slice(&gimmick.to_be_bytes());
    d.push(u8::from(done));
    d.extend_from_slice(&flags.to_be_bytes());
    u32s(&mut d, &vals, 3);
    pkt(0x1CC2, &d)
}

/// Shows (or removes, `shown` false) the minimap marker of `actor` (0x1CC3): `kind` 1 = monster, 0 = combat NPC;
/// `slot` indexes that kind's list in the capture row, which holds the icon.
pub fn marker(kind: u8, slot: u8, actor: u32, shown: bool) -> Vec<u8> {
    let mut d = vec![kind, slot];
    d.extend_from_slice(&actor.to_be_bytes());
    d.extend_from_slice(&[1, u8::from(shown), 0, 0, 0]);
    pkt(0x1CC3, &d)
}

/// Shows line `talk` of the field talk table in the field talk box (0x1CC5).
pub fn talk(talk: u16) -> Vec<u8> {
    pkt(0x1CC5, &talk.to_be_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts() {
        let h = hud_start(1000002, 7200, 0);
        assert_eq!(&h[..2], &[0x1C, 0xBD]);
        assert_eq!(h.len(), 2 + 12 + 6, "three u32 and six empty lists");
        assert_eq!(&h[2..6], &1000002u32.to_be_bytes());
        let o = objective(0, 35020021, false, Some((1, 1)), None);
        assert_eq!(
            o,
            [
                &[0x1C, 0xC2, 0][..],
                &35020021u32.to_be_bytes(),
                &[0],
                &1u32.to_be_bytes(),
                &[2],
                &1u32.to_be_bytes(),
                &1u32.to_be_bytes()
            ]
            .concat()
        );
        let c = objective(0, 35220001, false, None, Some(180));
        assert_eq!(&c[8..12], &2u32.to_be_bytes());
        assert_eq!(&c[12..], &[&[1u8][..], &180u32.to_be_bytes()].concat());
        assert_eq!(talk(7), vec![0x1C, 0xC5, 0, 7]);
        assert_eq!(
            marker(1, 2, 0x10, false),
            vec![0x1C, 0xC3, 1, 2, 0, 0, 0, 0x10, 1, 0, 0, 0, 0]
        );
    }
}
