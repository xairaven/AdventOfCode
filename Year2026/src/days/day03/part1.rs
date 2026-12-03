use crate::ProjectError;
use crate::days::day03::errors::Day03Error;

// Answer: 345

type Map = Vec<Vec<Object>>;

pub fn process(input: &str) -> Result<String, ProjectError> {
    let map = parse_map(input)?;
    let squares = count_squares(&map)?;

    Ok(squares.to_string())
}

fn count_squares(map: &Map) -> Result<usize, Day03Error> {
    type Error = Day03Error;

    let mut sum: usize = 0;
    let height = map.len();

    for (row_index, row) in map.iter().enumerate() {
        for (column_index, object) in row.iter().enumerate() {
            if matches!(object, Object::Ground) {
                continue;
            }

            let mut counter = height - 1;
            while counter != row_index {
                let object = map
                    .get(counter)
                    .ok_or(Error::BadRow(counter))?
                    .get(column_index)
                    .ok_or(Error::BadColumn(column_index))?;

                if matches!(object, Object::Ground) {
                    counter -= 1;
                    continue;
                }
                // At this moment we found vertical edge

                let edge_size = counter - row_index;

                // Checking other edges
                let edge_first = map
                    .get(row_index)
                    .ok_or(Error::BadRow(row_index))?
                    .get(column_index + edge_size);
                if !matches!(edge_first, Some(Object::Tree)) {
                    counter -= 1;
                    continue;
                }

                let edge_second = map
                    .get(counter)
                    .ok_or(Error::BadRow(counter))?
                    .get(column_index + edge_size);
                if !matches!(edge_second, Some(Object::Tree)) {
                    counter -= 1;
                    continue;
                }

                // Found square!
                sum += 1;

                counter -= 1;
            }
        }
    }

    Ok(sum)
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
        let input = ".#..#
.....
.....
.#..#
.....";

        let actual = process(input).unwrap();
        let expected = "1".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_03() {
        let input = ".....
.....
.##..
.##..
.....";

        let actual = process(input).unwrap();
        let expected = "1".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_04() {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";

        let actual = process(input).unwrap();
        let expected = "1".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_05() {
        let input = "#..#
.##.
.##.
#..#";

        let actual = process(input).unwrap();
        let expected = "2".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_06() {
        let input = "#...#
.....
..#.#
.....
#.#.#";

        let actual = process(input).unwrap();
        let expected = "2".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_07() {
        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

        let actual = process(input).unwrap();
        let expected = "2".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_08() {
        let input = ".##..
.##.#
.....
#.##.
..##.";

        let actual = process(input).unwrap();
        let expected = "2".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_09() {
        let input = "#.#.#
.....
#.#.#
.....
#.#.#";

        let actual = process(input).unwrap();
        let expected = "5".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_10() {
        let input = "#####
#####
#####
#####
#####";

        let actual = process(input).unwrap();
        let expected = "30".to_string();

        assert_eq!(actual, expected);
    }
}
