use crate::ProjectError;
use crate::days::day03::errors::Day03Error;

// Answer: 1525

type Map = Vec<Vec<Object>>;

pub fn process(input: &str) -> Result<String, ProjectError> {
    let map = parse_map(input)?;
    let squares = count_squares(&map)?;

    Ok(squares.to_string())
}

fn count_squares(map: &Map) -> Result<usize, Day03Error> {
    type Error = Day03Error;

    let mut squares = Vec::new();
    let height = map.len();
    let width = map.first().ok_or(Error::BadRow(0))?.len();
    let max_edge_size = if height > width { height } else { width };

    for (row_index, row) in map.iter().enumerate() {
        for (column_index, object) in row.iter().enumerate() {
            if matches!(object, Object::Ground) {
                continue;
            }
            // Found tree

            let current_coordinates = Coordinates {
                x: row_index,
                y: column_index,
            };

            let mut edge_size_counter = max_edge_size - 1;
            while edge_size_counter != 0 {
                let mut new_squares =
                    check_with_edge_size(map, current_coordinates, edge_size_counter);
                squares.append(&mut new_squares);

                edge_size_counter -= 1;
            }
        }
    }

    squares.sort_unstable();
    squares.dedup();

    Ok(squares.len())
}

fn check_with_edge_size(
    map: &Map, current_coordinates: Coordinates, edge_size: usize,
) -> Vec<Square> {
    let mut squares = Vec::new();
    let possible_rotations = find_possible_rotations(map, current_coordinates, edge_size);

    let i = current_coordinates.x;
    let j = current_coordinates.y;

    for rotation in possible_rotations {
        // Left
        let second_corner = Coordinates {
            x: i + rotation.0,
            y: j + rotation.1,
        };
        if !is_cell_possible_and_tree(map, second_corner) {
            continue;
        }

        // Down
        let third_i = second_corner.x + rotation.1;
        let Some(third_j) = second_corner.y.checked_sub(rotation.0) else {
            continue;
        };
        let third_corner = Coordinates {
            x: third_i,
            y: third_j,
        };
        if !is_cell_possible_and_tree(map, third_corner) {
            continue;
        }

        // Right
        let Some(fourth_i) = third_corner.x.checked_sub(rotation.0) else {
            continue;
        };
        let Some(fourth_j) = third_corner.y.checked_sub(rotation.1) else {
            continue;
        };
        let fourth_corner = Coordinates {
            x: fourth_i,
            y: fourth_j,
        };
        if !is_cell_possible_and_tree(map, fourth_corner) {
            continue;
        }

        squares.push(Square::new(vec![
            current_coordinates,
            second_corner,
            third_corner,
            fourth_corner,
        ]));
    }

    squares.sort_unstable();
    squares.dedup();

    squares
}

fn is_cell_possible_and_tree(map: &Map, coordinates: Coordinates) -> bool {
    if let Some(row) = map.get(coordinates.x)
        && let Some(object) = row.get(coordinates.y)
        && matches!(object, Object::Tree)
    {
        true
    } else {
        false
    }
}

fn find_possible_rotations(
    map: &Map, current_coordinates: Coordinates, edge_size: usize,
) -> Vec<(usize, usize)> {
    let mut possible_steps: Vec<(usize, usize)> = Vec::new();
    let mut down = edge_size;
    let mut right = 0;

    loop {
        if is_cell_possible_and_tree(
            map,
            Coordinates {
                x: current_coordinates.x + down,
                y: current_coordinates.y + right,
            },
        ) {
            possible_steps.push((down, right));
        }

        if down == 0 {
            break;
        }

        down -= 1;
        right += 1;
    }

    possible_steps
}

fn parse_map(input: &str) -> Result<Map, Day03Error> {
    let mut map: Vec<Vec<Object>> = Vec::new();

    for line in input.lines() {
        let mut row: Vec<Object> = Vec::new();

        for symbol in line.chars() {
            let object = Object::try_from(symbol)?;
            row.push(object);
        }

        map.push(row);
    }

    Ok(map)
}

#[derive(Debug, PartialOrd, PartialEq, Ord, Eq, Clone, Copy)]
struct Coordinates {
    pub x: usize,
    pub y: usize,
}

#[derive(Debug, PartialOrd, Ord, Eq, Clone)]
struct Square {
    pub corners: Vec<Coordinates>,
}

impl Square {
    pub fn new(mut corners: Vec<Coordinates>) -> Self {
        corners.sort_unstable();
        Self { corners }
    }
}

impl PartialEq for Square {
    fn eq(&self, other: &Self) -> bool {
        let mut self_corners = self.corners.clone();
        let mut other_corners = other.corners.clone();

        self_corners.sort_unstable();
        other_corners.sort_unstable();

        self_corners == other_corners
    }
}

enum Object {
    Tree,
    Ground,
}

impl TryFrom<char> for Object {
    type Error = Day03Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Tree),
            '.' => Ok(Self::Ground),
            _ => Err(Self::Error::UnknownSymbol(value)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_01() {
        let input = "#...#
.....
.....
.....
#...#";

        let actual = process(input).unwrap();
        let expected = "1".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_02() {
        let input = ".#...
....#
.....
#....
...#.";

        let actual = process(input).unwrap();
        let expected = "1".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_03() {
        let input = "..#..
.....
#...#
.....
..#..";

        let actual = process(input).unwrap();
        let expected = "1".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_04() {
        let input = "....#..
.......
#......
.......
......#
.......
..#....";

        let actual = process(input).unwrap();
        let expected = "1".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_05() {
        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

        let actual = process(input).unwrap();
        let expected = "6".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_06() {
        let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

        let actual = process(input).unwrap();
        let expected = "6".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_07() {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";

        let actual = process(input).unwrap();
        let expected = "5".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_08() {
        let input = "#######
#######
#######
#######
#######
#######
#######";

        let actual = process(input).unwrap();
        let expected = "196".to_string();

        assert_eq!(actual, expected);
    }
}
