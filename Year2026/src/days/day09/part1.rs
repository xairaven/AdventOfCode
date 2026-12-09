use crate::ProjectError;
use crate::days::day09::errors::Day09Error;
use std::collections::HashSet;
use std::hash::Hash;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

// Answer: 8036620203

pub fn process(input: &str) -> Result<String, ProjectError> {
    let mut map = parse_input(input)?;
    rebuild_map(&mut map);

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

fn rebuild_map(map: &mut Map) {
    let mut are_changes_possible = true;
    while are_changes_possible {
        are_changes_possible = mutate_map(map);
    }
}

fn mutate_map(map: &mut Map) -> bool {
    let mut to_change: Vec<((usize, usize), Object)> = Vec::new();

    for (i, row) in map.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            if !matches!(cell, Object::Damaged) {
                continue;
            }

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

            let mut for_intersection: Vec<Vec<Object>> = vec![];
            for (state, direction) in [
                (state_above, Direction::Above),
                (state_below, Direction::Below),
                (state_left, Direction::Left),
                (state_right, Direction::Right),
            ] {
                let mut state_objects = vec![];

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

            let variants = intersect_many(&for_intersection);
            let new = if variants.len() == 1
                && let Some(variant) = variants.first()
            {
                Some(*variant)
            } else {
                None
            };

            if let Some(object) = new {
                to_change.push(((i, j), object));
            }
        }
    }

    // Mutating map
    for ((i, j), object) in &to_change {
        let to_replace = map.get_mut(*i).and_then(|row| row.get_mut(*j));
        if let Some(to_replace) = to_replace {
            *to_replace = *object;
        }
    }

    !to_change.is_empty()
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
        let input = "...#..
......
F...F.
L..7..
......
...#..";

        let mut map = parse_input(input).unwrap();
        rebuild_map(&mut map);
        let actual = draw_map(map);

        let expected = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ"
            .to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_02() {
        let input = "F-7
|#|
L-J";

        let actual = process(input).unwrap();
        let expected = "50104".to_string();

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

        let expected = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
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
        let expected = "1853455".to_string();

        assert_eq!(actual, expected);
    }
}
