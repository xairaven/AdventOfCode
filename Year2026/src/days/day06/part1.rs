use crate::ProjectError;
use crate::days::day06::errors::Day06Error;
use std::collections::{HashMap, HashSet, VecDeque};

// Answer: 987

pub fn process(input: &str) -> Result<String, ProjectError> {
    let map = parse_input(input)?;
    let corners = find_corners(&map);
    let middle = find_middle(&map, &corners)?;

    Ok(middle.to_string())
}

type Error = Day06Error;
type Id = usize;
type Map = HashMap<Id, HashSet<Id>>;

fn find_middle(map: &Map, corners: &[Id]) -> Result<Id, Error> {
    let corners: [Id; 4] = corners
        .try_into()
        .map_err(|_| Error::NotFourCorners(corners.len()))?;

    let mut paths = Vec::new();

    for (id, corner) in corners.iter().enumerate() {
        for other_corner in corners.iter().skip(id + 1) {
            let path = bfs(map, *corner, *other_corner);
            paths.push(path);
        }
    }

    paths.sort_by_key(Vec::len);

    // Find path between diagonals
    let [.., first_diagonal, second_diagonal] = paths.as_slice() else {
        return Err(Error::NotFourCorners(corners.len()));
    };

    let first_corner = first_diagonal
        .first()
        .ok_or(Error::NotFourCorners(corners.len()))?;
    let second_corner = first_diagonal
        .last()
        .ok_or(Error::NotFourCorners(corners.len()))?;
    let third_corner = second_diagonal
        .first()
        .ok_or(Error::NotFourCorners(corners.len()))?;
    let fourth_corner = second_diagonal
        .last()
        .ok_or(Error::NotFourCorners(corners.len()))?;

    let first_edge = bfs(map, *first_corner, *third_corner);
    let second_edge = bfs(map, *second_corner, *fourth_corner);

    let first_middle = first_edge
        .get(first_edge.len() / 2)
        .ok_or(Error::NotFourCorners(first_edge.len()))?;
    let second_middle = second_edge
        .get(second_edge.len() / 2)
        .ok_or(Error::NotFourCorners(second_edge.len()))?;

    let middle_edge = bfs(map, *first_middle, *second_middle);

    let middle_element = middle_edge
        .get(middle_edge.len() / 2)
        .ok_or(Error::NotFourCorners(middle_edge.len()))?;

    Ok(*middle_element)
}

fn bfs(map: &Map, start: Id, goal: Id) -> Vec<Id> {
    let mut queue = VecDeque::from([start]);
    let mut visited = HashSet::from([start]);
    let mut parent: HashMap<Id, Id> = HashMap::new();

    let mut path: Vec<Id> = Vec::new();

    while let Some(node) = queue.pop_front() {
        if node == goal {
            path.push(goal);
            let mut current = goal;
            while let Some(previous) = parent.get(&current) {
                path.push(*previous);
                current = *previous;
            }
            path.reverse();
            return path;
        }

        if let Some(neighbors) = map.get(&node) {
            for neighbor in neighbors {
                if visited.insert(*neighbor) {
                    parent.insert(*neighbor, node);
                    queue.push_back(*neighbor);
                }
            }
        }
    }

    path
}

fn find_corners(map: &Map) -> Vec<Id> {
    let mut corners: Vec<Id> = Vec::new();

    for (id, connections) in map {
        if connections.len() == 2 {
            corners.push(*id);
        }
    }

    assert_eq!(corners.len(), 4);

    corners
}

fn parse_input(input: &str) -> Result<Map, Error> {
    let mut map: Map = HashMap::new();

    for line in input.lines() {
        let (light, connected_lights) = line
            .split_once('-')
            .ok_or_else(|| Error::NoDashInLine(line.to_string()))?;
        let light: Id = light.parse().map_err(Error::ParseNumber)?;

        for connected_light in connected_lights.split(',') {
            let connected_light: Id =
                connected_light.parse().map_err(Error::ParseNumber)?;

            let connections = map.entry(light).or_default();
            connections.insert(connected_light);
            let connections = map.entry(connected_light).or_default();
            connections.insert(light);
        }
    }

    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_01() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

        let actual = process(input).unwrap();
        let expected = "6".to_string();

        assert_eq!(actual, expected);
    }
}
