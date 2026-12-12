#![allow(clippy::indexing_slicing, reason = "Because I am exhausted")]
#![allow(clippy::cast_possible_truncation, reason = "Because I am exhausted")]
#![allow(clippy::too_many_lines, reason = "Because I am exhausted")]

use crate::ProjectError;
use crate::days::day12::errors::Day12Error;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

// Answer: 969026638395306

pub fn process(input: &str) -> Result<String, ProjectError> {
    let rooms = parse_input(input)?;
    let result = solve(&rooms, 9)?;

    Ok(result.to_string())
}

type Error = Day12Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Portal {
    Top(usize),
    Bottom(usize),
    Left(usize),
    Right(usize),
}

#[derive(Debug, Clone)]
struct CompressedRoom {
    side_portals: usize,
    edges: HashMap<Portal, Vec<(Portal, usize)>>,
}

#[derive(Debug, Clone)]
struct RoomTemplate {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<Cell>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Wall,
    Empty,
}

impl TryFrom<char> for Cell {
    type Error = Day12Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Wall),
            '.' => Ok(Self::Empty),
            _ => Err(Error::UnknownCellSymbol(value)),
        }
    }
}

fn solve(rooms: &HashMap<char, RoomTemplate>, expansions: usize) -> Result<usize, Error> {
    let root_template = rooms.get(&'T').ok_or(Error::MissingRootRoom)?;
    let grid_size = root_template.recursive.len();

    let mut current_level: HashMap<char, CompressedRoom> =
        HashMap::with_capacity(rooms.len());
    for (&name, template) in rooms {
        if template.recursive.len() != grid_size || template.mundane.len() != grid_size {
            return Err(Error::InvalidGridDimensions);
        }
        for row in &template.recursive {
            if row.len() != grid_size {
                return Err(Error::InvalidGridDimensions);
            }
            for &ch in row {
                if !rooms.contains_key(&ch) {
                    return Err(Error::UndefinedRoom(ch));
                }
            }
        }
        for row in &template.mundane {
            if row.len() != grid_size {
                return Err(Error::InvalidGridDimensions);
            }
        }

        let compressed = build_base_room(name, &template.mundane)?;
        current_level.insert(name, compressed);
    }

    for _ in 0..expansions {
        let mut next_level: HashMap<char, CompressedRoom> =
            HashMap::with_capacity(rooms.len());
        for (&name, template) in rooms {
            let expanded = expand_room(&template.recursive, &current_level)?;
            next_level.insert(name, expanded);
        }
        current_level = next_level;
    }

    let final_root = current_level.get(&'T').ok_or(Error::MissingRootRoom)?;
    let mut best_steps: Option<usize> = None;

    for &src_portal in final_root.edges.keys() {
        if !matches!(src_portal, Portal::Left(_)) {
            continue;
        }
        let distances = dijkstra_all(&final_root.edges, src_portal);

        for (&dst_portal, &dist) in &distances {
            if matches!(dst_portal, Portal::Right(_)) {
                best_steps = Some(best_steps.map_or(dist, |best| best.min(dist)));
            }
        }
    }

    best_steps.ok_or(Error::PathNotFound)
}

fn build_base_room(name: char, grid: &[Vec<Cell>]) -> Result<CompressedRoom, Error> {
    let n = grid.len();
    let last = n - 1;

    let find_opening = |coords: Vec<(usize, usize)>| -> Result<(usize, usize), Error> {
        let mut openings = coords
            .into_iter()
            .filter(|&(r, c)| grid[r][c] == Cell::Empty);
        let first = openings.next().ok_or(Error::InvalidWallOpenings(name))?;
        if openings.next().is_some() {
            return Err(Error::InvalidWallOpenings(name));
        }
        Ok(first)
    };

    let top_pos = find_opening((0..n).map(|c| (0, c)).collect())?;
    let bottom_pos = find_opening((0..n).map(|c| (last, c)).collect())?;
    let left_pos = find_opening((0..n).map(|r| (r, 0)).collect())?;
    let right_pos = find_opening((0..n).map(|r| (r, last)).collect())?;

    let doors = [
        (Portal::Top(0), top_pos),
        (Portal::Bottom(0), bottom_pos),
        (Portal::Left(0), left_pos),
        (Portal::Right(0), right_pos),
    ];

    let mut edges: HashMap<Portal, Vec<(Portal, usize)>> = HashMap::new();

    for &(src_portal, start_pos) in &doors {
        let dist_grid = bfs_grid(grid, start_pos);
        let mut reachable = Vec::new();

        for &(dst_portal, (dr, dc)) in &doors {
            if src_portal != dst_portal && dist_grid[dr][dc] != usize::MAX {
                reachable.push((dst_portal, dist_grid[dr][dc]));
            }
        }

        if !reachable.is_empty() {
            edges.insert(src_portal, reachable);
        }
    }

    Ok(CompressedRoom {
        side_portals: 1,
        edges,
    })
}

fn bfs_grid(grid: &[Vec<Cell>], start: (usize, usize)) -> Vec<Vec<usize>> {
    let n = grid.len();
    let mut dist = vec![vec![usize::MAX; n]; n];
    let mut queue = VecDeque::new();

    dist[start.0][start.1] = 0;
    queue.push_back(start);

    while let Some((r, c)) = queue.pop_front() {
        let next_cost = dist[r][c] + 1;

        for (dr, dc) in [(-1_isize, 0_isize), (1, 0), (0, -1), (0, 1)] {
            if let (Some(nr), Some(nc)) =
                (r.checked_add_signed(dr), c.checked_add_signed(dc))
                && nr < n
                && nc < n
                && grid[nr][nc] == Cell::Empty
                && dist[nr][nc] > next_cost
            {
                dist[nr][nc] = next_cost;
                queue.push_back((nr, nc));
            }
        }
    }

    dist
}

fn expand_room(
    layout: &[Vec<char>], prev_level: &HashMap<char, CompressedRoom>,
) -> Result<CompressedRoom, Error> {
    type SubNode = (usize, usize, Portal);

    let k = layout.len();
    let sample_room = prev_level.values().next().ok_or(Error::MissingRootRoom)?;
    let sub_portals = sample_room.side_portals;
    let total_side_portals = k * sub_portals;

    let mut adj: HashMap<SubNode, Vec<(SubNode, usize)>> = HashMap::new();

    // copy only live internal compressed edges from each sub-room
    for (r, row) in layout.iter().enumerate() {
        for (c, &room_char) in row.iter().enumerate() {
            let sub_room = prev_level
                .get(&room_char)
                .ok_or(Error::UndefinedRoom(room_char))?;

            for (&from_portal, neighbors) in &sub_room.edges {
                let entry = adj.entry((r, c, from_portal)).or_default();
                for &(to_portal, weight) in neighbors {
                    entry.push(((r, c, to_portal), weight));
                }
            }
        }
    }

    // connect adjacent sub-rooms across shared internal boundaries ONLY if both sides have live portals
    for r in 0..k {
        for c in 0..k {
            if c + 1 < k {
                let left_sub = prev_level
                    .get(&layout[r][c])
                    .ok_or(Error::UndefinedRoom(layout[r][c]))?;
                let right_sub = prev_level
                    .get(&layout[r][c + 1])
                    .ok_or(Error::UndefinedRoom(layout[r][c + 1]))?;

                for &portal in left_sub.edges.keys() {
                    if let Portal::Right(p) = portal {
                        let right_portal = Portal::Left(p);
                        if right_sub.edges.contains_key(&right_portal) {
                            let left_node = (r, c, portal);
                            let right_node = (r, c + 1, right_portal);
                            adj.entry(left_node).or_default().push((right_node, 1));
                            adj.entry(right_node).or_default().push((left_node, 1));
                        }
                    }
                }
            }

            if r + 1 < k {
                let top_sub = prev_level
                    .get(&layout[r][c])
                    .ok_or(Error::UndefinedRoom(layout[r][c]))?;
                let bottom_sub = prev_level
                    .get(&layout[r + 1][c])
                    .ok_or(Error::UndefinedRoom(layout[r + 1][c]))?;

                for &portal in top_sub.edges.keys() {
                    if let Portal::Bottom(p) = portal {
                        let bottom_portal = Portal::Top(p);
                        if bottom_sub.edges.contains_key(&bottom_portal) {
                            let top_node = (r, c, portal);
                            let bottom_node = (r + 1, c, bottom_portal);
                            adj.entry(top_node).or_default().push((bottom_node, 1));
                            adj.entry(bottom_node).or_default().push((top_node, 1));
                        }
                    }
                }
            }
        }
    }

    // collect ONLY live outer boundary portals of the new macro-room
    let mut outer_portals: Vec<(Portal, SubNode)> = Vec::new();
    for sub_idx in 0..k {
        let top_room = prev_level
            .get(&layout[0][sub_idx])
            .ok_or(Error::UndefinedRoom(layout[0][sub_idx]))?;
        for &portal in top_room.edges.keys() {
            if let Portal::Top(p) = portal {
                outer_portals
                    .push((Portal::Top(sub_idx * sub_portals + p), (0, sub_idx, portal)));
            }
        }

        let bottom_room = prev_level
            .get(&layout[k - 1][sub_idx])
            .ok_or(Error::UndefinedRoom(layout[k - 1][sub_idx]))?;
        for &portal in bottom_room.edges.keys() {
            if let Portal::Bottom(p) = portal {
                outer_portals.push((
                    Portal::Bottom(sub_idx * sub_portals + p),
                    (k - 1, sub_idx, portal),
                ));
            }
        }

        let left_room = prev_level
            .get(&layout[sub_idx][0])
            .ok_or(Error::UndefinedRoom(layout[sub_idx][0]))?;
        for &portal in left_room.edges.keys() {
            if let Portal::Left(p) = portal {
                outer_portals.push((
                    Portal::Left(sub_idx * sub_portals + p),
                    (sub_idx, 0, portal),
                ));
            }
        }

        let right_room = prev_level
            .get(&layout[sub_idx][k - 1])
            .ok_or(Error::UndefinedRoom(layout[sub_idx][k - 1]))?;
        for &portal in right_room.edges.keys() {
            if let Portal::Right(p) = portal {
                outer_portals.push((
                    Portal::Right(sub_idx * sub_portals + p),
                    (sub_idx, k - 1, portal),
                ));
            }
        }
    }

    // run Dijkstra only from live outer portals
    let mut compressed_edges: HashMap<Portal, Vec<(Portal, usize)>> =
        HashMap::with_capacity(outer_portals.len());

    for &(src_outer, src_node) in &outer_portals {
        let dists = dijkstra_all(&adj, src_node);
        let mut reachable = Vec::new();

        for &(dst_outer, dst_node) in &outer_portals {
            if src_outer != dst_outer
                && let Some(&cost) = dists.get(&dst_node)
            {
                reachable.push((dst_outer, cost));
            }
        }

        if !reachable.is_empty() {
            compressed_edges.insert(src_outer, reachable);
        }
    }

    Ok(CompressedRoom {
        side_portals: total_side_portals,
        edges: compressed_edges,
    })
}

fn dijkstra_all<N>(adj: &HashMap<N, Vec<(N, usize)>>, start: N) -> HashMap<N, usize>
where
    N: Copy + Eq + std::hash::Hash + Ord,
{
    let mut dists: HashMap<N, usize> = HashMap::new();
    let mut heap: BinaryHeap<Reverse<(usize, N)>> = BinaryHeap::new();

    dists.insert(start, 0);
    heap.push(Reverse((0, start)));

    while let Some(Reverse((cost, node))) = heap.pop() {
        if let Some(&best) = dists.get(&node)
            && cost > best
        {
            continue;
        }

        if let Some(neighbors) = adj.get(&node) {
            for &(next_node, weight) in neighbors {
                let next_cost = cost + weight;
                let is_better = match dists.get(&next_node) {
                    Some(&prev) => next_cost < prev,
                    None => true,
                };

                if is_better {
                    dists.insert(next_node, next_cost);
                    heap.push(Reverse((next_cost, next_node)));
                }
            }
        }
    }

    dists
}

fn parse_input(input: &str) -> Result<HashMap<char, RoomTemplate>, Error> {
    let mut rooms: HashMap<char, RoomTemplate> = HashMap::new();
    let mut lines = input.lines().peekable();

    while let Some(raw_line) = lines.next() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        let name = parse_room_header(line)?;

        while lines.peek().is_some_and(|l| l.trim().is_empty()) {
            lines.next();
        }

        let mut recursive: Vec<Vec<char>> = Vec::new();
        while let Some(&next_line) = lines.peek() {
            let trimmed = next_line.trim();
            if trimmed.is_empty() {
                break;
            }
            recursive.push(trimmed.chars().collect());
            lines.next();
        }

        while lines.peek().is_some_and(|l| l.trim().is_empty()) {
            lines.next();
        }

        let mut mundane: Vec<Vec<Cell>> = Vec::new();
        while let Some(&next_line) = lines.peek() {
            let trimmed = next_line.trim();
            if trimmed.is_empty() {
                break;
            }
            let mut row = Vec::with_capacity(trimmed.len());
            for ch in trimmed.chars() {
                row.push(Cell::try_from(ch)?);
            }
            mundane.push(row);
            lines.next();
        }

        if recursive.is_empty() || mundane.is_empty() {
            return Err(Error::MissingGrid(name));
        }

        rooms.insert(name, RoomTemplate { recursive, mundane });
    }

    Ok(rooms)
}

fn parse_room_header(line: &str) -> Result<char, Error> {
    let stripped = line
        .strip_prefix("Room \"")
        .and_then(|s| s.strip_suffix("\":"))
        .ok_or_else(|| Error::InvalidHeader(line.to_string()))?;

    let mut chars = stripped.chars();
    let name = chars
        .next()
        .ok_or_else(|| Error::InvalidHeader(line.to_string()))?;
    if chars.next().is_some() {
        return Err(Error::InvalidHeader(line.to_string()));
    }

    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_01() {
        let input = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;

        let actual = process(input).unwrap();
        let expected = "19472200".to_string();

        assert_eq!(actual, expected);
    }
}
