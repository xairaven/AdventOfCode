use crate::ProjectError;
use crate::days::day09::errors::Day09Error;
use std::collections::HashSet;
use std::hash::Hash;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

// Answer: 8779430887

pub fn process(input: &str) -> Result<String, ProjectError> {
    let mut map = parse_input(input)?;
    rebuild_map(&mut map)?;

    let time = calculate_time(&map);
    Ok(time.to_string())
}

fn calculate_time(map: &Map) -> usize {
    let mut sum = 0;

    for (i, row) in map.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            let factor = 1 + i + j * 1000;
            let time = cell.base_time().unwrap_or_default() * factor;
            sum += time;
        }
    }

    sum
}

fn rebuild_map(map: &mut Map) -> Result<(), Error> {
    let total_traces = map
        .iter()
        .flatten()
        .filter(|&&obj| !matches!(obj, Object::Obstruction))
        .count();

    solve(map.clone(), total_traces)?.map_or(Err(Error::NoValidSingleLoop), |solved| {
        *map = solved;
        Ok(())
    })
}

fn solve(mut map: Map, total_traces: usize) -> Result<Option<Map>, Error> {
    // propagate deterministic deductions
    loop {
        match mutate_map(&mut map) {
            Ok(true) => {},
            Ok(false) => break,
            Err(()) => return Ok(None),
        }
    }

    // check for premature closed loops or verify complete single loop
    if !is_valid_circuit(&map, total_traces)? {
        return Ok(None);
    }

    // find the damaged cell with the fewest valid candidates
    let mut best_cell: Option<((usize, usize), Vec<Object>)> = None;

    for (i, row) in map.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            if !matches!(cell, Object::Damaged) {
                continue;
            }

            let variants = get_variants(&map, i, j);
            if variants.is_empty() {
                return Ok(None);
            }

            let is_better = match &best_cell {
                None => true,
                Some((_, best_vars)) => variants.len() < best_vars.len(),
            };

            if is_better {
                best_cell = Some(((i, j), variants));
            }
        }
    }

    // if no damaged cells remain and circuit check passed, we found the solution
    let Some(((target_i, target_j), candidates)) = best_cell else {
        return Ok(Some(map));
    };

    // branch on each candidate
    for candidate in candidates {
        let mut next_map = map.clone();
        if let Some(cell) = next_map.get_mut(target_i).and_then(|r| r.get_mut(target_j)) {
            *cell = candidate;
        }

        if let Some(solved) = solve(next_map, total_traces)? {
            return Ok(Some(solved));
        }
    }

    Ok(None)
}

fn is_valid_circuit(map: &Map, total_traces: usize) -> Result<bool, Error> {
    let rows = map.len();
    let cols = map.first().map_or(0, Vec::len);
    let mut visited = vec![vec![false; cols]; rows];

    for r in 0..rows {
        for c in 0..cols {
            let Some(&obj) = map.get(r).and_then(|row| row.get(c)) else {
                continue;
            };

            if matches!(obj, Object::Obstruction | Object::Damaged)
                || *visited
                    .get(r)
                    .and_then(|row| row.get(c))
                    .ok_or(Error::IndexOutOfBounds(r, c))?
            {
                continue;
            }

            // walk the connected component of known trace tiles
            let mut stack = vec![(r, c)];
            *visited
                .get_mut(r)
                .and_then(|row| row.get_mut(c))
                .ok_or(Error::IndexOutOfBounds(r, c))? = true;
            let mut count = 0;
            let mut touches_damaged = false;

            while let Some((curr_r, curr_c)) = stack.pop() {
                count += 1;
                let Some(&curr_obj) = map.get(curr_r).and_then(|row| row.get(curr_c))
                else {
                    continue;
                };

                for (dir, dr, dc) in [
                    (Direction::Above, -1_isize, 0_isize),
                    (Direction::Below, 1, 0),
                    (Direction::Left, 0, -1),
                    (Direction::Right, 0, 1),
                ] {
                    if curr_obj.state_by_direction(dir) != ConnectionState::MustConnect {
                        continue;
                    }

                    let next_r = curr_r.cast_signed() + dr;
                    let next_c = curr_c.cast_signed() + dc;

                    let neighbor = if next_r >= 0 && next_c >= 0 {
                        map.get(next_r.cast_unsigned())
                            .and_then(|row| row.get(next_c.cast_unsigned()))
                            .copied()
                    } else {
                        None
                    };

                    match neighbor {
                        Some(Object::Damaged) => {
                            touches_damaged = true;
                        },
                        Some(Object::Obstruction) | None => {
                            // A known trace pointing into a wall or out of bounds is invalid
                            return Ok(false);
                        },
                        Some(next_obj) => {
                            if next_obj.state_by_direction(dir.opposite())
                                != ConnectionState::MustConnect
                            {
                                return Ok(false);
                            }

                            let nr = next_r.cast_unsigned();
                            let nc = next_c.cast_unsigned();

                            let visited_next = visited
                                .get_mut(nr)
                                .and_then(|row| row.get_mut(nc))
                                .ok_or(Error::IndexOutOfBounds(nr, nc))?;
                            if !*visited_next {
                                *visited_next = true;
                                stack.push((nr, nc));
                            }
                        },
                    }
                }
            }

            // if a component has no open ends (does not touch any damaged), it is a closed loop.
            // A closed loop is only valid if it includes every single trace tile on the board.
            if !touches_damaged && count < total_traces {
                return Ok(false);
            }
        }
    }

    Ok(true)
}

fn get_variants(map: &Map, i: usize, j: usize) -> Vec<Object> {
    let above = map
        .get((i.cast_signed() - 1).cast_unsigned())
        .and_then(|row| row.get(j));
    let below = map.get(i + 1).and_then(|row| row.get(j));
    let left = map
        .get(i)
        .and_then(|row| row.get((j.cast_signed() - 1).cast_unsigned()));
    let right = map.get(i).and_then(|row| row.get(j + 1));

    let state_above = above
        .unwrap_or(&Object::Obstruction)
        .state_by_direction(Direction::Below);
    let state_below = below
        .unwrap_or(&Object::Obstruction)
        .state_by_direction(Direction::Above);
    let state_left = left
        .unwrap_or(&Object::Obstruction)
        .state_by_direction(Direction::Right);
    let state_right = right
        .unwrap_or(&Object::Obstruction)
        .state_by_direction(Direction::Left);

    let mut for_intersection: Vec<Vec<Object>> = Vec::with_capacity(4);
    for (state, direction) in [
        (state_above, Direction::Above),
        (state_below, Direction::Below),
        (state_left, Direction::Left),
        (state_right, Direction::Right),
    ] {
        let mut state_objects = Vec::new();

        for object in Object::iter() {
            if matches!(object, Object::Obstruction | Object::Damaged) {
                continue;
            }
            let state_by_direction = object.state_by_direction(direction);
            let is_valid =
                state == ConnectionState::Unknown || state == state_by_direction;

            if is_valid {
                state_objects.push(object);
            }
        }

        for_intersection.push(state_objects);
    }

    intersect_many(&for_intersection)
}

fn mutate_map(map: &mut Map) -> Result<bool, ()> {
    let mut to_change: Vec<((usize, usize), Object)> = Vec::new();

    for (i, row) in map.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            if !matches!(cell, Object::Damaged) {
                continue;
            }

            let variants = get_variants(map, i, j);
            if variants.is_empty() {
                return Err(());
            }

            if variants.len() == 1
                && let Some(&variant) = variants.first()
            {
                to_change.push(((i, j), variant));
            }
        }
    }

    // Mutating map
    for ((i, j), object) in &to_change {
        if let Some(to_replace) = map.get_mut(*i).and_then(|row| row.get_mut(*j)) {
            *to_replace = *object;
        }
    }

    Ok(!to_change.is_empty())
}

type Error = Day09Error;
type Map = Vec<Vec<Object>>;

#[derive(Debug, Copy, Clone, PartialEq)]
enum ConnectionState {
    MustConnect,
    Unknown,
    Cannot,
}

#[derive(Debug, Copy, Clone)]
enum Direction {
    Left,
    Right,
    Above,
    Below,
}

impl Direction {
    const fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Above => Self::Below,
            Self::Below => Self::Above,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, EnumIter)]
enum Object {
    Obstruction,
    Damaged,
    VerticalTrace,
    HorizontalTrace,
    CornerBelowRight,
    CornerBelowLeft,
    CornerAboveRight,
    CornerAboveLeft,
}

impl Object {
    pub const fn base_time(self) -> Option<usize> {
        match self {
            Self::Obstruction | Self::Damaged => None,
            Self::VerticalTrace => Some(2),
            Self::HorizontalTrace => Some(3),
            Self::CornerBelowRight => Some(5),
            Self::CornerBelowLeft => Some(7),
            Self::CornerAboveRight => Some(11),
            Self::CornerAboveLeft => Some(13),
        }
    }

    pub fn state_by_direction(self, direction: Direction) -> ConnectionState {
        if matches!(self, Self::Obstruction) {
            return ConnectionState::Cannot;
        }
        if matches!(self, Self::Damaged) {
            return ConnectionState::Unknown;
        }

        match direction {
            Direction::Left => match self {
                Self::VerticalTrace | Self::CornerBelowRight | Self::CornerAboveRight => {
                    ConnectionState::Cannot
                },
                Self::HorizontalTrace | Self::CornerBelowLeft | Self::CornerAboveLeft => {
                    ConnectionState::MustConnect
                },
                _ => unreachable!(),
            },
            Direction::Right => match self {
                Self::VerticalTrace | Self::CornerBelowLeft | Self::CornerAboveLeft => {
                    ConnectionState::Cannot
                },
                Self::HorizontalTrace
                | Self::CornerBelowRight
                | Self::CornerAboveRight => ConnectionState::MustConnect,
                _ => unreachable!(),
            },
            Direction::Above => match self {
                Self::VerticalTrace | Self::CornerAboveRight | Self::CornerAboveLeft => {
                    ConnectionState::MustConnect
                },
                Self::HorizontalTrace
                | Self::CornerBelowRight
                | Self::CornerBelowLeft => ConnectionState::Cannot,
                _ => unreachable!(),
            },
            Direction::Below => match self {
                Self::VerticalTrace | Self::CornerBelowRight | Self::CornerBelowLeft => {
                    ConnectionState::MustConnect
                },
                Self::HorizontalTrace
                | Self::CornerAboveRight
                | Self::CornerAboveLeft => ConnectionState::Cannot,
                _ => unreachable!(),
            },
        }
    }
}

impl TryFrom<char> for Object {
    type Error = Day09Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Obstruction),
            '.' => Ok(Self::Damaged),
            '|' => Ok(Self::VerticalTrace),
            '-' => Ok(Self::HorizontalTrace),
            'F' => Ok(Self::CornerBelowRight),
            '7' => Ok(Self::CornerBelowLeft),
            'L' => Ok(Self::CornerAboveRight),
            'J' => Ok(Self::CornerAboveLeft),
            _ => Err(Error::UnexpectedCharacter(value)),
        }
    }
}

fn parse_input(input: &str) -> Result<Map, Error> {
    let mut map = Vec::new();

    for line in input.lines() {
        let mut row = Vec::new();

        for symbol in line.chars() {
            let object = Object::try_from(symbol)?;
            row.push(object);
        }

        map.push(row);
    }

    Ok(map)
}

pub fn intersect_many<T: Eq + Hash + Clone>(arrays: &[Vec<T>]) -> Vec<T> {
    let Some((first, rest)) = arrays.split_first() else {
        return Vec::new();
    };

    // Start with unique elements from the first array
    let mut common: HashSet<T> = first.iter().cloned().collect();

    // Keep only elements that also exist in each subsequent array
    for arr in rest {
        if common.is_empty() {
            break; // Early exit if no common elements remain
        }
        let other_set: HashSet<&T> = arr.iter().collect();
        common.retain(|item| other_set.contains(item));
    }

    common.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw_map(map: Map) -> String {
        let mut string = String::new();

        for row in map {
            for object in row {
                let symbol = match object {
                    Object::HorizontalTrace => '-',
                    Object::Obstruction => '#',
                    Object::Damaged => '.',
                    Object::VerticalTrace => '|',
                    Object::CornerBelowRight => 'F',
                    Object::CornerBelowLeft => '7',
                    Object::CornerAboveRight => 'L',
                    Object::CornerAboveLeft => 'J',
                };

                string.push(symbol);
            }

            string.push('\n');
        }

        string.pop();

        string
    }

    #[test]
    fn example_01() {
        let input = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

        let mut map = parse_input(input).unwrap();
        rebuild_map(&mut map);
        let actual = draw_map(map);

        let expected = "F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ"
            .to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_02() {
        let input = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

        let actual = process(input).unwrap();
        let expected = "662985".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_03() {
        let input = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

        let mut map = parse_input(input).unwrap();
        rebuild_map(&mut map);
        let actual = draw_map(map);

        let expected = "F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J"
            .to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_04() {
        let input = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

        let actual = process(input).unwrap();
        let expected = "2663193".to_string();

        assert_eq!(actual, expected);
    }
}
