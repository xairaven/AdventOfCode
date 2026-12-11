use crate::ProjectError;
use crate::days::day11::errors::Day11Error;

// Answer: 5680816

pub fn process(input: &str) -> Result<String, ProjectError> {
    let id: usize = 2026;
    let operations = parse_input(input.trim())?;
    let result = calculate(id, &operations);

    Ok(result.to_string())
}

type Error = Day11Error;

fn calculate(id: usize, operations: &[(Operation, Option<Guard>)]) -> isize {
    let mut accumulator = id.cast_signed();

    for (operation, guard) in operations {
        if let Some(guard) = guard {
            match guard {
                Guard::Greater(value) => {
                    if accumulator <= *value {
                        continue;
                    }
                },
                Guard::Less(value) => {
                    if accumulator >= *value {
                        continue;
                    }
                },
            }
        }

        accumulator = match operation {
            Operation::Plus(value) => accumulator + value,
            Operation::Minus(value) => value - accumulator,
        }
    }

    accumulator
}

#[derive(Debug)]
enum Operation {
    Plus(isize),
    Minus(isize),
}

#[derive(Debug)]
enum Guard {
    Greater(isize),
    Less(isize),
}

fn parse_input(input: &str) -> Result<Vec<(Operation, Option<Guard>)>, Error> {
    let mut operations: Vec<(Operation, Option<Guard>)> = Vec::new();

    for line in input.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let operation_identifier = words.get(3).ok_or(Error::LineStructure)?;
        let operation = if operation_identifier.eq(&"+") {
            let number: isize = words
                .get(4)
                .ok_or(Error::LineStructure)?
                .parse()
                .map_err(Error::ParseNumberError)?;
            Operation::Plus(number)
        } else {
            let number: isize = words
                .get(2)
                .ok_or(Error::LineStructure)?
                .parse()
                .map_err(Error::ParseNumberError)?;
            Operation::Minus(number)
        };

        if !words.contains(&"if") {
            operations.push((operation, None));
            continue;
        }

        let guard_identifier = words.get(7).ok_or(Error::LineStructure)?;
        let number: isize = words
            .get(8)
            .ok_or(Error::LineStructure)?
            .parse()
            .map_err(Error::ParseNumberError)?;
        let guard = if guard_identifier.eq(&"<") {
            Guard::Less(number)
        } else {
            Guard::Greater(number)
        };

        operations.push((operation, Some(guard)));
    }

    Ok(operations)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_01() {
        let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

        let actual = process(input).unwrap();
        let expected = "3545".to_string();

        assert_eq!(actual, expected);
    }
}
