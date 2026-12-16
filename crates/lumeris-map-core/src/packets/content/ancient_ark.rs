//! Ancient Ark capture window packets: capture start and end, the goal lists, the timer, talk scenes and the minimap
//! icons. Arrays are a count byte and the items; lists longer than the client takes are cut.

/// Most goal ids the client keeps per list.
pub const MAX_GOALS: usize = 35;

fn op(op: u16) -> Vec<u8> {
    op.to_be_bytes().to_vec()
}

fn u32s(d: &mut Vec<u8>, v: &[u32]) {
    let v = &v[..v.len().min(MAX_GOALS)];
    d.push(v.len() as u8);
    v.iter().for_each(|x| d.extend_from_slice(&x.to_be_bytes()));
}

fn bytes(d: &mut Vec<u8>, v: &[u8]) {
    let v = &v[..v.len().min(MAX_GOALS)];
    d.push(v.len() as u8);
    d.extend_from_slice(v);
}

/// Capture started (0x1FAB): the capture id and its time limit in seconds.
pub fn capture_start(capture: u32, seconds: u32) -> Vec<u8> {
    let mut d = op(0x1FAB);
    d.extend_from_slice(&capture.to_be_bytes());
    d.extend_from_slice(&seconds.to_be_bytes());
    d
}

/// Floor goals (0x1FAC): clears the goal lists and the floor grid, then lists the floor's main goals with one state
/// byte each (1 = done).
pub fn floor_goals(floor: u8, goals: &[(u32, u8)]) -> Vec<u8> {
    let mut d = op(0x1FAC);
    d.push(floor);
    u32s(&mut d, &goals.iter().map(|g| g.0).collect::<Vec<_>>());
    bytes(&mut d, &goals.iter().map(|g| g.1).collect::<Vec<_>>());
    d
}

/// Room entered (0x1FAD): grid page 1..25, the room map, its BGM (0 keeps the current one), the room goals with
/// their states and the situation lines.
pub fn room(page: u8, map: u32, bgm: u32, goals: &[(u32, u8)], situation: &[u32]) -> Vec<u8> {
    let mut d = op(0x1FAD);
    d.push(page);
    d.extend_from_slice(&map.to_be_bytes());
    d.extend_from_slice(&bgm.to_be_bytes());
    u32s(&mut d, &goals.iter().map(|g| g.0).collect::<Vec<_>>());
    bytes(&mut d, &goals.iter().map(|g| g.1).collect::<Vec<_>>());
    u32s(&mut d, situation);
    d
}

/// Time left (0x1FB0), seconds.
pub fn time_left(seconds: u32) -> Vec<u8> {
    let mut d = op(0x1FB0);
    d.extend_from_slice(&seconds.to_be_bytes());
    d
}

/// What a goal line shows next to its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoalCount {
    None,
    /// "N Left" from done and total.
    Left { done: u32, total: u32 },
    /// "N s Left", counted down by the client.
    Seconds(u32),
}

/// Goal added or changed (0x1FB1): list 0 floor goals, 1 room goals, 2 situation; state 1 = done.
pub fn goal(list: u8, gimmick: u32, state: u8, count: GoalCount) -> Vec<u8> {
    let mut d = op(0x1FB1);
    d.push(list);
    d.extend_from_slice(&gimmick.to_be_bytes());
    d.push(state);
    let (flags, values) = match count {
        GoalCount::None => (0u32, vec![]),
        GoalCount::Left { done, total } => (1, vec![done, total]),
        GoalCount::Seconds(s) => (2, vec![s]),
    };
    d.extend_from_slice(&flags.to_be_bytes());
    u32s(&mut d, &values);
    d
}

/// Capture finished (0x1FB2): the time shown in the reward room, seconds.
pub fn capture_end(seconds: u32) -> Vec<u8> {
    let mut d = op(0x1FB2);
    d.extend_from_slice(&seconds.to_be_bytes());
    d
}

/// Minimap icon (0x1FB3) of capture slot `slot` (kind 0 combat NPC, 1 monster). `show` false removes it; `hp` is the
/// HP percent the client checks against its announcement thresholds.
#[allow(clippy::too_many_arguments)]
pub fn icon(kind: u8, slot: u8, actor: u32, variant: u8, show: bool, x: u8, y: u8, hp: u8) -> Vec<u8> {
    let mut d = op(0x1FB3);
    d.extend_from_slice(&[kind, slot]);
    d.extend_from_slice(&actor.to_be_bytes());
    d.extend_from_slice(&[variant, u8::from(show), x, y, hp]);
    d
}

/// Talk scene (0x1FB4): one row of the capture talk table.
pub fn talk(id: u16) -> Vec<u8> {
    let mut d = op(0x1FB4);
    d.extend_from_slice(&id.to_be_bytes());
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts() {
        assert_eq!(capture_start(200014, 3600), [0x1F, 0xAB, 0, 3, 0x0D, 0x4E, 0, 0, 0x0E, 0x10]);
        assert_eq!(floor_goals(0, &[(50000000, 0), (50000001, 1)]).len(), 2 + 1 + 1 + 8 + 1 + 2);
        assert_eq!(
            goal(0, 50000002, 0, GoalCount::Left { done: 1, total: 5 }),
            [0x1F, 0xB1, 0, 0x02, 0xFA, 0xF0, 0x82, 0, 0, 0, 0, 1, 2, 0, 0, 0, 1, 0, 0, 0, 5]
        );
        assert_eq!(goal(0, 1, 0, GoalCount::Seconds(45))[12..], [1, 0, 0, 0, 45]);
        assert_eq!(goal(0, 1, 1, GoalCount::None).len(), 13);
        assert_eq!(icon(0, 2, 7, 1, true, 10, 20, 99), [0x1F, 0xB3, 0, 2, 0, 0, 0, 7, 1, 1, 10, 20, 99]);
        assert_eq!(talk(10003), [0x1F, 0xB4, 0x27, 0x13]);
        assert_eq!(room(13, 80030000, 0, &[], &[]).len(), 2 + 1 + 4 + 4 + 1 + 1 + 1);
        let many: Vec<(u32, u8)> = (0..40).map(|i| (i, 0)).collect();
        assert_eq!(floor_goals(0, &many)[3], MAX_GOALS as u8);
    }
}
