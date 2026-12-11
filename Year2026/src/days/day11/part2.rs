use crate::ProjectError;
use crate::days::day11::errors::Day11Error;

// Answer: 170447164030312

pub fn process(input: &str) -> Result<String, ProjectError> {
    let item_number: usize = 2026;
    let operations = parse_input(input.trim())?;
    let result = count_location_ids(item_number, operations);

    Ok(result.to_string())
}

type Error = Day11Error;
type Range = (isize, isize);

fn count_location_ids(
    item_number: usize, mut operations: Vec<(Operation, Option<Guard>)>,
) -> usize {
    operations.reverse();

    let target = item_number.cast_signed();
    let mut ranges: Vec<Range> = vec![(target, target)];

    for (operation, guard) in operations {
        let mut next_ranges: Vec<Range> = Vec::with_capacity(ranges.len() * 2);

        for (lo, hi) in ranges {
            match guard {
                None => {
                    // Instruction always executed: invert the entire range
                    next_ranges.push(operation.invert_range(lo, hi));
                },
                Some(guard_cond) => {
                    // Branch 1: instruction was skipped (previous value failed the guard)
                    if let Some(skipped) = guard_cond.filter_false(lo, hi) {
                        next_ranges.push(skipped);
                    }

                    // Branch 2: instruction executed (invert first, then keep values satisfying the guard)
                    let (inv_lo, inv_hi) = operation.invert_range(lo, hi);
                    if let Some(executed) = guard_cond.filter_true(inv_lo, inv_hi) {
                        next_ranges.push(executed);
                    }
                },
            }
        }

        ranges = merge_ranges(next_ranges);
    }

    ranges
        .into_iter()
        .map(|(lo, hi)| (hi - lo + 1).cast_unsigned())
        .sum()
}

fn merge_ranges(mut ranges: Vec<Range>) -> Vec<Range> {
    if ranges.is_empty() {
        return ranges;
    }

    ranges.sort_unstable_by_key(|&(lo, _)| lo);
    let mut merged: Vec<Range> = Vec::with_capacity(ranges.len());

    for (lo, hi) in ranges {
        if let Some((_, last_hi)) = merged.last_mut()
            && lo <= *last_hi + 1
        {
            *last_hi = (*last_hi).max(hi);
        } else {
            merged.push((lo, hi));
        }
    }

    merged
}

#[derive(Debug, Clone, Copy)]
enum Operation {
    Plus(isize),
    Minus(isize),
}

impl Operation {
    const fn invert_range(self, lo: isize, hi: isize) -> Range {
        match self {
            // forward: curr = prev + x  =>  Inverse: prev = curr - x
            Self::Plus(x) => (lo - x, hi - x),
            // forward: curr = x - prev  =>  Inverse: prev = x - curr
            Self::Minus(x) => (x - hi, x - lo),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Guard {
    Greater(isize),
    Less(isize),
}

impl Guard {
    // keeps the sub-range of `[lo, hi]` that satisfies the guard condition.
    fn filter_true(self, lo: isize, hi: isize) -> Option<Range> {
        let (new_lo, new_hi) = match self {
            Self::Greater(y) => (lo.max(y + 1), hi),
            Self::Less(y) => (lo, hi.min(y - 1)),
        };

        (new_lo <= new_hi).then_some((new_lo, new_hi))
    }

    // keeps the sub-range of `[lo, hi]` that violates the guard condition.
    fn filter_false(self, lo: isize, hi: isize) -> Option<Range> {
        let (new_lo, new_hi) = match self {
            Self::Greater(y) => (lo, hi.min(y)),
            Self::Less(y) => (lo.max(y), hi),
        };

        (new_lo <= new_hi).then_some((new_lo, new_hi))
    }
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
        let expected = "40".to_string();

        assert_eq!(actual, expected);
    }
}
