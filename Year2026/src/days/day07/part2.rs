use crate::ProjectError;
use crate::days::day07::errors::Day07Error;
use std::collections::{BTreeMap, HashMap};

// Answer: 13231,15187

pub fn process(input: &str) -> Result<String, ProjectError> {
    let system = parse_input(input)?;
    let result = system.solve_for(SEARCH_ID)?;

    Ok(format!("{},{}", result.0, result.1))
}

type Error = Day07Error;
type Var = usize;

const SEARCH_ID: &str = "X";

#[derive(Debug, Default)]
struct System {
    names: HashMap<String, Var>,
    equations: Vec<Equation>,
}

#[derive(Debug, Clone)]
struct Equation {
    // Variable -> coefficient
    terms: BTreeMap<Var, i64>,
    // Right-hand side for (x, y)
    rhs: (i64, i64),
}

impl System {
    fn var(&mut self, name: &str) -> Var {
        let next = self.names.len();
        *self.names.entry(name.to_string()).or_insert(next)
    }

    fn add(&mut self, terms: &[(&str, i64)], rhs: (i64, i64)) {
        let mut map: BTreeMap<Var, i64> = BTreeMap::new();
        for (name, coefficient) in terms {
            let var = self.var(name);
            *map.entry(var).or_insert(0) += coefficient;
        }
        map.retain(|_, coefficient| *coefficient != 0);

        self.equations.push(Equation { terms: map, rhs });
    }

    fn solve_for(&self, name: &str) -> Result<(i64, i64), Error> {
        let var = *self.names.get(name).ok_or(Error::ResultNotFound)?;

        let x = self.solve_axis(var, |rhs| rhs.0)?;
        let y = self.solve_axis(var, |rhs| rhs.1)?;

        Ok((x, y))
    }

    fn solve_axis(
        &self, target: Var, axis: impl Fn((i64, i64)) -> i64,
    ) -> Result<i64, Error> {
        // Pivot variable -> fully reduced row (coefficient of pivot is 1,
        // and no other pivot variable appears in the row).
        let mut pivots: BTreeMap<Var, Row> = BTreeMap::new();

        for equation in &self.equations {
            let mut row = Row {
                terms: equation
                    .terms
                    .iter()
                    .map(|(var, coefficient)| (*var, Ratio::from(*coefficient)))
                    .collect(),
                rhs: Ratio::from(axis(equation.rhs)),
            };

            // Eliminate all existing pivot variables from the new row
            let present: Vec<Var> = row
                .terms
                .keys()
                .filter(|var| pivots.contains_key(var))
                .copied()
                .collect();
            for var in present {
                if let Some(factor) = row.terms.get(&var).copied()
                    && let Some(pivot_row) = pivots.get(&var)
                {
                    row.subtract(pivot_row, factor);
                }
            }

            // Pick a new pivot
            let Some((&pivot, &coefficient)) = row.terms.iter().next() else {
                if !row.rhs.is_zero() {
                    return Err(Error::InconsistentSystem);
                }
                // Redundant equation
                continue;
            };
            row.divide(coefficient);

            // Remove the new pivot from all existing rows (Gauss-Jordan)
            for other in pivots.values_mut() {
                if let Some(factor) = other.terms.get(&pivot).copied() {
                    other.subtract(&row, factor);
                }
            }

            pivots.insert(pivot, row);
        }

        let row = pivots.get(&target).ok_or(Error::ResultNotFound)?;
        if row.terms.len() != 1 {
            // Target still depends on free variables
            return Err(Error::ResultNotFound);
        }

        row.rhs.to_integer().ok_or(Error::NotInteger)
    }
}

#[derive(Debug, Clone)]
struct Row {
    terms: BTreeMap<Var, Ratio>,
    rhs: Ratio,
}

impl Row {
    // self -= factor * other
    fn subtract(&mut self, other: &Self, factor: Ratio) {
        for (var, coefficient) in &other.terms {
            let entry = self.terms.entry(*var).or_insert(Ratio::ZERO);
            *entry = entry.sub(factor.mul(*coefficient));
            if entry.is_zero() {
                self.terms.remove(var);
            }
        }
        self.rhs = self.rhs.sub(factor.mul(other.rhs));
    }

    fn divide(&mut self, divisor: Ratio) {
        for coefficient in self.terms.values_mut() {
            *coefficient = coefficient.div(divisor);
        }
        self.rhs = self.rhs.div(divisor);
    }
}

// Exact rational number, always normalized (den > 0, gcd(num, den) == 1)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Ratio {
    num: i128,
    den: i128,
}

impl Ratio {
    const ZERO: Self = Self { num: 0, den: 1 };

    fn new(num: i128, den: i128) -> Self {
        let sign = if den < 0 { -1 } else { 1 };
        let divisor = gcd(num, den).max(1);
        Self {
            num: sign * num / divisor,
            den: sign * den / divisor,
        }
    }

    const fn is_zero(self) -> bool {
        self.num == 0
    }

    fn mul(self, other: Self) -> Self {
        Self::new(self.num * other.num, self.den * other.den)
    }

    fn div(self, other: Self) -> Self {
        Self::new(self.num * other.den, self.den * other.num)
    }

    fn sub(self, other: Self) -> Self {
        Self::new(
            self.num * other.den - other.num * self.den,
            self.den * other.den,
        )
    }

    fn to_integer(self) -> Option<i64> {
        if self.den == 1 {
            i64::try_from(self.num).ok()
        } else {
            None
        }
    }
}

impl From<i64> for Ratio {
    fn from(value: i64) -> Self {
        Self {
            num: i128::from(value),
            den: 1,
        }
    }
}

const fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn parse_pair(value: &str) -> Result<(i64, i64), Error> {
    let (x, y) = value
        .split_once(',')
        .ok_or_else(|| Error::Coordinates(value.to_string()))?;

    let x: i64 = x.parse().map_err(Error::CoordinateNumber)?;
    let y: i64 = y.parse().map_err(Error::CoordinateNumber)?;

    Ok((x, y))
}

fn parse_input(input: &str) -> Result<System, Error> {
    let mut system = System::default();

    for line in input.lines() {
        let words: Vec<&str> = line.split_ascii_whitespace().collect();

        match words.as_slice() {
            [] => {},
            // Z is between X and Y  ->  2Z - X - Y = 0
            [z, "is", "between", x, "and", y] => {
                system.add(&[(z, 2), (x, -1), (y, -1)], (0, 0));
            },
            // X is at a,b  ->  X = (a, b)
            [x, "is", "at", coordinates] => {
                let coordinates = parse_pair(coordinates)?;
                system.add(&[(x, 1)], coordinates);
            },
            // Y is +a,+b from X  ->  Y - X = (a, b)
            [y, "is", delta, "from", x] => {
                let delta =
                    parse_pair(delta).map_err(|_| Error::Delta((*delta).to_string()))?;
                system.add(&[(y, 1), (x, -1)], delta);
            },
            _ => return Err(Error::LineStructure(line.to_string())),
        }
    }

    Ok(system)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_x_from_shovel() {
        // Part 1 example, but F is renamed to X and never defined;
        // the SHOVEL location is given instead.
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between X and C
SHOVEL is at 10185,13797
D is between E and B";

        let actual = process(input).unwrap();
        let expected = "9960,13817".to_string();

        assert_eq!(actual, expected);
    }

    #[test]
    fn example_x_from_two_definitions() {
        // X is never defined and Q is unknown, but both definitions of
        // M share Q, so X must be at the same place as P.
        let input = "P is at 100,200
M is between X and Q
M is between P and Q";

        let actual = process(input).unwrap();
        let expected = "100,200".to_string();

        assert_eq!(actual, expected);
    }
}
