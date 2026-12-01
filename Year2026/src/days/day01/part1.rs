use crate::ProjectError;
use crate::days::day01::errors::Day01Error;
use std::collections::HashMap;

// Answer: 239018234

type Id = usize;
type Occurrences = usize;

pub fn process(input: &str) -> Result<String, ProjectError> {
    let mut map: HashMap<Id, Occurrences> = HashMap::new();
    for line in input.split('\n') {
        let number = line.parse().map_err(Day01Error::InputToNumber)?;
        let occurrences = map.entry(number).or_insert(0);
        *occurrences += 1;
    }

    let mut entries: Vec<(Id, Occurrences)> = map.into_iter().collect();
    entries.sort_by_key(|tuple| std::cmp::Reverse(tuple.1));

    let ids: Vec<Id> = entries.into_iter().take(3).map(|(k, _)| k).collect();

    let mut multiply: Id = 1;
    for id in ids {
        multiply *= id;
    }

    Ok(multiply.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

        let actual = process(input).unwrap();
        let expected = "186276".to_string();

        assert_eq!(actual, expected);
    }
}
