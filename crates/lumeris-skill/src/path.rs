//! Grid path search shared by the mob AI and the partner AI.

use std::collections::HashMap;

use lumeris_db::map::MapInfo;

#[derive(Clone, Copy)]
struct Node {
    x: i32,
    y: i32,
    g: i32,
    f: i32,
    prev: Option<u32>,
}

/// The open set. It iterates in slot order and reuses freed slots last-freed-first; that order decides which of several
/// nodes with the same f is taken, so it shapes the path. The index map is only looked up, never iterated.
#[derive(Default)]
struct Opened {
    slots: Vec<Option<(i32, u32)>>,
    free: Vec<usize>,
    index: HashMap<i32, usize>,
}

impl Opened {
    fn get(&self, k: i32) -> Option<u32> {
        self.index.get(&k).and_then(|&s| self.slots[s]).map(|(_, n)| n)
    }

    fn add(&mut self, k: i32, n: u32) {
        let s = match self.free.pop() {
            Some(s) => {
                self.slots[s] = Some((k, n));
                s
            }
            None => {
                self.slots.push(Some((k, n)));
                self.slots.len() - 1
            }
        };
        self.index.insert(k, s);
    }

    fn remove(&mut self, k: i32) {
        if let Some(s) = self.index.remove(&k) {
            self.slots[s] = None;
            self.free.push(s);
        }
    }

    fn clear(&mut self) {
        *self = Self::default();
    }

    fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    fn values(&self) -> impl Iterator<Item = u32> + '_ {
        self.slots.iter().flatten().map(|&(_, n)| n)
    }
}

fn walkable(info: &MapInfo, x: i32, y: i32) -> bool {
    match (u8::try_from(x), u8::try_from(y)) {
        (Ok(x), Ok(y)) => info.walkable_at(x, y) == Some(2),
        _ => false,
    }
}

/// Opens every walkable neighbour of `at` (`i` outer, `j` inner); an already open neighbour that is cheaper than going
/// through `node` becomes the returned "current" node.
fn neighbor(info: &MapInfo, nodes: &mut Vec<Node>, opened: &mut Opened, at: u32, to: (i32, i32)) -> u32 {
    let node = nodes[at as usize];
    let mut res = at;
    for i in node.x - 1..=node.x + 1 {
        for j in node.y - 1..=node.y + 1 {
            if j == -1 || i == -1 || (i == node.x && j == node.y) {
                continue;
            }
            if i >= i32::from(info.width) || j >= i32::from(info.height) || !walkable(info, i, j) {
                continue;
            }
            let k = i * 1000 + j;
            let step = if i == node.x || j == node.y { 10 } else { 14 };
            match opened.get(k) {
                None => {
                    let g = node.g + step;
                    let h = (to.0 - i).abs() * 10 + (to.1 - j).abs() * 10;
                    nodes.push(Node { x: i, y: j, g, f: g + h, prev: Some(at) });
                    opened.add(k, (nodes.len() - 1) as u32);
                }
                Some(t) => {
                    if node.g + step > nodes[t as usize].g {
                        res = t;
                    }
                }
            }
        }
    }
    res
}

/// Path cells from `from` (excluded) to `to`; `[from]` when the target is out of range, not walkable or equal to
/// `from`. Not textbook A*: no closed set, no G improvement, at most 1000 expansions, so an unreachable target yields a
/// long partial path. Every step is sent to the client, which walks it as is.
pub fn find_path(info: &MapInfo, from: (u8, u8), to: (u8, u8)) -> Vec<(u8, u8)> {
    if u16::from(to.0) > info.width.saturating_sub(1)
        || u16::from(to.1) > info.height.saturating_sub(1)
        || info.walkable_at(to.0, to.1) != Some(2)
        || from == to
    {
        return vec![from];
    }
    let to_i = (i32::from(to.0), i32::from(to.1));
    let mut nodes = vec![Node { x: i32::from(from.0), y: i32::from(from.1), g: 0, f: 0, prev: None }];
    let mut opened = Opened::default();
    neighbor(info, &mut nodes, &mut opened, 0, to_i);
    let mut current = 0u32;
    let mut count = 0;
    while !opened.is_empty() {
        if count > 1000 {
            break;
        }
        let mut shortest: Option<u32> = None;
        let mut best = i32::MAX;
        let mut reached = false;
        for n in opened.values() {
            let nd = nodes[n as usize];
            if (nd.x, nd.y) == to_i {
                shortest = Some(n);
                reached = true;
                break;
            }
            if nd.f < best {
                best = nd.f;
                shortest = Some(n);
            }
        }
        if reached {
            opened.clear();
        }
        // every open node has f < i32::MAX, so a shortest exists
        let Some(s) = shortest else { break };
        current = s;
        if opened.is_empty() {
            break;
        }
        let sn = nodes[s as usize];
        opened.remove(sn.x * 1000 + sn.y);
        current = neighbor(info, &mut nodes, &mut opened, s, to_i);
        count += 1;
    }
    let mut path = Vec::new();
    let mut c = nodes[current as usize];
    while let Some(p) = c.prev {
        // cells come from the u8 grid, so they fit
        path.push((c.x as u8, c.y as u8));
        c = nodes[p as usize];
    }
    path.reverse();
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(walk: impl Fn(u8, u8) -> bool) -> MapInfo {
        let mut w = vec![0u8; 25];
        for y in 0..5u8 {
            for x in 0..5u8 {
                if walk(x, y) {
                    w[usize::from(y) * 5 + usize::from(x)] = 2;
                }
            }
        }
        MapInfo { width: 5, height: 5, walkable: w.into(), ..Default::default() }
    }

    /// Fixed paths on 5x5 grids: straight, diagonal, around a wall, unreachable and partial.
    #[test]
    fn tv11_find_path() {
        let all = map(|_, _| true);
        assert_eq!(find_path(&all, (0, 0), (3, 0)), [(1, 0), (2, 0), (3, 0)]);
        assert_eq!(find_path(&all, (0, 0), (2, 2)), [(1, 1), (2, 2)]);
        assert_eq!(find_path(&all, (0, 0), (4, 1)), [(1, 1), (2, 1), (3, 1), (4, 1)]);
        assert_eq!(find_path(&all, (2, 2), (2, 2)), [(2, 2)]);
        let wall = map(|x, y| !(x == 2 && y <= 3));
        assert_eq!(find_path(&wall, (0, 0), (4, 0)), [(1, 1), (1, 2), (1, 3), (2, 4), (3, 3), (4, 2), (4, 1), (4, 0)]);
        assert_eq!(find_path(&map(|x, y| (x, y) != (4, 0)), (0, 0), (4, 0)), [(0, 0)]);
        assert_eq!(find_path(&all, (0, 0), (5, 0)), [(0, 0)]);
        let full = find_path(&map(|x, _| x != 2), (0, 0), (4, 0));
        assert_eq!(full.len(), 168);
        assert_eq!(full[..5], [(1, 1), (1, 0), (1, 1), (1, 0), (1, 1)]);
        assert_eq!(full[165..], [(1, 2), (1, 3), (1, 4)]);
        assert!(find_path(&map(|x, y| (x, y) == (0, 0) || (x, y) == (4, 4)), (0, 0), (4, 4)).is_empty());
    }
}
