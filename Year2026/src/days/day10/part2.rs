#![allow(clippy::indexing_slicing, reason = "Because I am exhausted")]
#![allow(clippy::cast_possible_truncation, reason = "Because I am exhausted")]

use crate::ProjectError;
use crate::days::day10::errors::Day10Error;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

// Answer: 689375232

pub fn process(input: &str) -> Result<String, ProjectError> {
    let regions = parse_input(input)?;
    let result = get_result(&regions)?;

    Ok(result.to_string())
}

type Error = Day10Error;
type Coord = (usize, usize);
type Region = Vec<Vec<Cell>>;

const MAX_ROBOTS: usize = 32;

#[derive(Debug, Clone, Copy)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const ALL: [Self; 4] = [Self::Up, Self::Down, Self::Left, Self::Right];

    const fn delta(self) -> (isize, isize) {
        match self {
            Self::Up => (-1, 0),
            Self::Down => (1, 0),
            Self::Left => (0, -1),
            Self::Right => (0, 1),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct PackedState([u16; MAX_ROBOTS]);

impl PackedState {
    fn from_coords(coords: &mut [Coord]) -> Self {
        coords.sort_unstable();
        let mut packed = [u16::MAX; MAX_ROBOTS];
        for (idx, &(r, c)) in coords.iter().enumerate() {
            packed[idx] = ((r as u16) << 8) | (c as u16);
        }
        Self(packed)
    }

    fn unpack(self, count: usize, out: &mut [Coord; MAX_ROBOTS]) {
        for (idx, slot) in out.iter_mut().take(count).enumerate() {
            let cell = self.0[idx] as usize;
            *slot = (cell >> 8, cell & 0xFF);
        }
    }
}

fn get_result(regions: &[Region]) -> Result<usize, Error> {
    let mut product = 1;

    for region in regions {
        let min_steps = solve_region_astar(region).ok_or(Error::PathNotFound)?;
        product *= min_steps;
    }

    Ok(product)
}

fn solve_region_astar(region: &Region) -> Option<usize> {
    let rows = region.len();
    let cols = region.first().map_or(0, Vec::len);

    let mut initial_robots: Vec<Coord> = Vec::new();
    let mut shelters: HashSet<Coord> = HashSet::new();

    for (i, row) in region.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            match cell {
                Cell::Robot => initial_robots.push((i, j)),
                Cell::Shelter => {
                    shelters.insert((i, j));
                },
                Cell::Path | Cell::Crystal => {},
            }
        }
    }

    let count = initial_robots.len();
    if count == 0 {
        return Some(0);
    }
    if count > MAX_ROBOTS {
        return None;
    }

    let dist_grid = compute_shelter_distances(region, rows, cols);
    let start_state = PackedState::from_coords(&mut initial_robots);
    let start_h = heuristic(&initial_robots, &dist_grid);

    if start_h == 0 && initial_robots.iter().all(|pos| shelters.contains(pos)) {
        return Some(0);
    }

    let mut best_g: HashMap<PackedState, usize> = HashMap::new();
    let mut heap: BinaryHeap<Reverse<(usize, usize, PackedState)>> = BinaryHeap::new();

    best_g.insert(start_state, 0);
    heap.push(Reverse((start_h, 0, start_state)));

    let mut current_buf = [(0, 0); MAX_ROBOTS];
    let mut next_buf = [(0, 0); MAX_ROBOTS];

    while let Some(Reverse((_f, g, state))) = heap.pop() {
        if let Some(&recorded_g) = best_g.get(&state)
            && g > recorded_g
        {
            continue;
        }

        state.unpack(count, &mut current_buf);
        let current_slice = &current_buf[..count];

        if current_slice.iter().all(|pos| shelters.contains(pos)) {
            return Some(g);
        }

        let next_g = g + 1;
        for direction in Direction::ALL {
            step_broadcast_in_place(
                region,
                current_slice,
                direction,
                &mut next_buf[..count],
            );
            let next_slice = &mut next_buf[..count];

            let h = heuristic(next_slice, &dist_grid);
            if h == usize::MAX {
                continue;
            }

            let next_state = PackedState::from_coords(next_slice);
            let is_better = match best_g.get(&next_state) {
                Some(&prev_g) => next_g < prev_g,
                None => true,
            };

            if is_better {
                best_g.insert(next_state, next_g);
                heap.push(Reverse((next_g + h, next_g, next_state)));
            }
        }
    }

    None
}

fn compute_shelter_distances(
    region: &Region, rows: usize, cols: usize,
) -> Vec<Vec<usize>> {
    let mut dist = vec![vec![usize::MAX; cols]; rows];
    let mut queue = VecDeque::new();

    for (r, row) in region.iter().enumerate() {
        for (c, cell) in row.iter().enumerate() {
            if matches!(cell, Cell::Shelter) {
                dist[r][c] = 0;
                queue.push_back((r, c));
            }
        }
    }

    while let Some((r, c)) = queue.pop_front() {
        let next_d = dist[r][c] + 1;
        for dir in Direction::ALL {
            let (dr, dc) = dir.delta();
            if let (Some(nr), Some(nc)) =
                (r.checked_add_signed(dr), c.checked_add_signed(dc))
                && nr < rows
                && nc < cols
                && !matches!(region[nr][nc], Cell::Crystal)
                && dist[nr][nc] > next_d
            {
                dist[nr][nc] = next_d;
                queue.push_back((nr, nc));
            }
        }
    }

    dist
}

fn heuristic(robots: &[Coord], dist_grid: &[Vec<usize>]) -> usize {
    let mut max_dist = 0;
    for &(r, c) in robots {
        let d = dist_grid[r][c];
        if d == usize::MAX {
            return usize::MAX;
        }
        max_dist = max_dist.max(d);
    }
    max_dist
}

fn step_broadcast_in_place(
    region: &Region, robots: &[Coord], direction: Direction, targets: &mut [Coord],
) {
    let (di, dj) = direction.delta();
    let count = robots.len();

    for (idx, &(r, c)) in robots.iter().enumerate() {
        let next_r = r.checked_add_signed(di);
        let next_c = c.checked_add_signed(dj);

        let can_step = match (next_r, next_c) {
            (Some(nr), Some(nc)) => region
                .get(nr)
                .and_then(|row| row.get(nc))
                .is_some_and(|cell| !matches!(cell, Cell::Crystal)),
            _ => false,
        };

        if can_step && let (Some(nr), Some(nc)) = (next_r, next_c) {
            targets[idx] = (nr, nc);
        } else {
            targets[idx] = (r, c);
        }
    }

    let mut changed = true;
    while changed {
        changed = false;
        for idx in 0..count {
            if targets[idx] == robots[idx] {
                continue;
            }

            #[allow(clippy::suspicious_operation_groupings, reason = "Because it's not")]
            let blocked_by_stationary = (0..count).any(|other| {
                other != idx
                    && targets[other] == robots[other]
                    && targets[idx] == robots[other]
            });

            if blocked_by_stationary {
                targets[idx] = robots[idx];
                changed = true;
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
enum Cell {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl TryFrom<char> for Cell {
    type Error = Day10Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Self::Path),
            '#' => Ok(Self::Crystal),
            '@' => Ok(Self::Robot),
            'S' => Ok(Self::Shelter),
            _ => Err(Error::UnknownSymbol(value)),
        }
    }
}

fn parse_input(input: &str) -> Result<Vec<Region>, Error> {
    let mut regions = Vec::new();
    let mut region = Vec::new();

    for line in input.lines() {
        if line.trim().is_empty() {
            if !region.is_empty() {
                regions.push(std::mem::take(&mut region));
            }
            continue;
        }

        let mut row = Vec::new();
        for symbol in line.chars() {
            let cell = Cell::try_from(symbol)?;
            row.push(cell);
        }
        region.push(row);
    }

    if !region.is_empty() {
        regions.push(region);
    }

    Ok(regions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_01() {
        let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

        let actual = process(input).unwrap();
        let expected = "11424".to_string();

        assert_eq!(actual, expected);
    }
}
