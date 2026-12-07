use crate::ProjectError;
use crate::days::day07::errors::Day07Error;
use std::collections::HashMap;

// Answer: 14615,12431

pub fn process(input: &str) -> Result<String, ProjectError> {
    let map = parse_input(input)?;
    let result = search_result(&map)?;

    let result = format!("{},{}", result.x, result.y);

    Ok(result)
}

type Error = Day07Error;
type Id = String;
type InstructionMap = HashMap<Id, LocationInstruction>;
type CoordinateMap = HashMap<Id, Coordinates>;

const SHOVEL_ID: &str = "SHOVEL";

fn search_result(map: &InstructionMap) -> Result<Coordinates, Error> {
    let mut coordinate_map: CoordinateMap = HashMap::new();

    search(&SHOVEL_ID.to_string(), map, &mut coordinate_map)
}

fn search(
    id: &Id, instructions: &InstructionMap, coordinate_map: &mut CoordinateMap,
) -> Result<Coordinates, Error> {
    let instruction = instructions
        .get(id)
        .ok_or_else(|| Day07Error::InstructionNotFound(id.clone()))?;

    let coordinates = match instruction {
        LocationInstruction::At(coordinates) => *coordinates,
        LocationInstruction::Relative(delta, id) => {
            let coordinates_relative =
                search_update_coordinate_map(id, instructions, coordinate_map)?;
            Coordinates {
                x: usize::try_from(coordinates_relative.x.cast_signed() + delta.x)
                    .map_err(Error::CastUsize)?,
                y: usize::try_from(coordinates_relative.y.cast_signed() + delta.y)
                    .map_err(Error::CastUsize)?,
            }
        },
        LocationInstruction::Between(first, second) => {
            let mut coordinates_two = vec![];
            for id in [first, second] {
                let coordinates =
                    search_update_coordinate_map(id, instructions, coordinate_map)?;
                coordinates_two.push(coordinates);
            }

            let [first, second, ..] = coordinates_two.as_slice() else {
                return Err(Day07Error::InstructionNotFound(format!(
                    "{first}, {second}"
                )));
            };

            Coordinates {
                x: usize::midpoint(first.x, second.x),
                y: usize::midpoint(first.y, second.y),
            }
        },
    };

    Ok(coordinates)
}

fn search_update_coordinate_map(
    id: &Id, instructions: &InstructionMap, coordinate_map: &mut CoordinateMap,
) -> Result<Coordinates, Error> {
    let coordinates = if let Some(coordinates) = coordinate_map.get(id) {
        *coordinates
    } else {
        let coordinates = search(id, instructions, coordinate_map)?;
        coordinate_map.insert(id.clone(), coordinates);
        coordinates
    };

    Ok(coordinates)
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
struct Coordinates {
    pub x: usize,
    pub y: usize,
}

impl TryFrom<&str> for Coordinates {
    type Error = Day07Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let (x, y) = value
            .split_once(',')
            .ok_or_else(|| Error::Coordinates(value.to_string()))?;

        let x: usize = x.parse().map_err(Error::CoordinateNumber)?;
        let y: usize = y.parse().map_err(Error::CoordinateNumber)?;

        Ok(Self { x, y })
    }
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
struct Delta {
    pub x: isize,
    pub y: isize,
}

impl TryFrom<&str> for Delta {
    type Error = Day07Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let (x, y) = value
            .split_once(',')
            .ok_or_else(|| Error::Delta(value.to_string()))?;

        let x: isize = x.parse().map_err(Error::DeltaNumber)?;
        let y: isize = y.parse().map_err(Error::DeltaNumber)?;

        Ok(Self { x, y })
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
enum LocationInstruction {
    At(Coordinates),
    Relative(Delta, Id),
    Between(Id, Id),
}

fn parse_input(input: &str) -> Result<InstructionMap, Error> {
    let mut map: InstructionMap = HashMap::new();

    for line in input.lines() {
        let words: Vec<&str> = line.split_ascii_whitespace().collect();

        let id = words
            .first()
            .ok_or_else(|| Error::LineStructure(line.to_string()))?
            .to_string();

        let instruction = if line.contains("between") {
            let between_first = words
                .get(3)
                .ok_or_else(|| Error::LineStructure(line.to_string()))?
                .to_string();
            let between_second = words
                .get(5)
                .ok_or_else(|| Error::LineStructure(line.to_string()))?
                .to_string();

            LocationInstruction::Between(between_first, between_second)
        } else if line.contains("at") {
            let coordinates = words
                .get(3)
                .ok_or_else(|| Error::LineStructure(line.to_string()))?
                .to_string();
            let coordinates = Coordinates::try_from(coordinates.as_str())?;

            LocationInstruction::At(coordinates)
        } else {
            let relative = words
                .get(2)
                .ok_or_else(|| Error::LineStructure(line.to_string()))?
                .to_string();

            let from = words
                .get(4)
                .ok_or_else(|| Error::LineStructure(line.to_string()))?
                .to_string();

            let relative = Delta::try_from(relative.as_str())?;

            LocationInstruction::Relative(relative, from)
        };

        map.insert(id, instruction);
    }

    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_01() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

        let actual = process(input).unwrap();
        let expected = "10185,13797".to_string();

        assert_eq!(actual, expected);
    }
}
