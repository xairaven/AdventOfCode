use crate::ProjectError;
use crate::days::day06::errors::Day06Error;
use std::collections::{HashMap, HashSet, VecDeque};

// Answer: 31,53

pub fn process(input: &str) -> Result<String, ProjectError> {
    let map = parse_input(input)?;
    let corners = find_corners(&map);
    let mut array_map = build_array(&map, &corners)?;
    rotate_until_right(&mut array_map)?;
    let result = find_result(&array_map)?;

    Ok(result)
}

type Error = Day06Error;
type Id = usize;
type Map = HashMap<Id, HashSet<Id>>;

const ID_1_COORDINATES: (isize, isize) = (47, 30);
const ID_2_COORDINATES: (isize, isize) = (29, 59);
const ID_3_COORDINATES: (isize, isize) = (56, 35);
const DELTA_SECOND: (isize, isize) = (
    ID_2_COORDINATES.0 - ID_1_COORDINATES.0,
    ID_2_COORDINATES.1 - ID_1_COORDINATES.1,
);
const DELTA_THIRD: (isize, isize) = (
    ID_3_COORDINATES.0 - ID_1_COORDINATES.0,
    ID_3_COORDINATES.1 - ID_1_COORDINATES.1,
);

fn find_result(matrix: &[Vec<Id>]) -> Result<String, Error> {
    const SEARCHING_FOR: usize = 2026;

    let mut delta: Option<(isize, isize)> = None;
    for (i, row) in matrix.iter().enumerate() {
        for (j, element) in row.iter().enumerate() {
            if *element == 1 {
                let i = ID_1_COORDINATES.0 - i.cast_signed();
                let j = ID_1_COORDINATES.1 - j.cast_signed();
                delta = Some((i, j));
                break;
            }
        }
    }
    let delta = delta.ok_or(Error::DidNotFoundResult)?;

    for (i, row) in matrix.iter().enumerate() {
        for (j, element) in row.iter().enumerate() {
            if *element == SEARCHING_FOR {
                let result = format!(
                    "{},{}",
                    i.cast_signed() + delta.0,
                    j.cast_signed() + delta.1
                );
                return Ok(result);
            }
        }
    }

    Err(Error::DidNotFoundResult)
}

fn rotate_until_right(matrix: &mut [Vec<Id>]) -> Result<(), Error> {
    if is_rotated_right(matrix) {
        return Ok(());
    }

    for _ in 1..4 {
        rotate_90_clockwise(matrix)?;
        if is_rotated_right(matrix) {
            return Ok(());
        }
    }

    for row in &mut *matrix {
        row.reverse();
    }
    for _ in 1..=4 {
        rotate_90_clockwise(matrix)?;
        if is_rotated_right(matrix) {
            return Ok(());
        }
    }

    Err(Error::DidNotFoundRotation)
}

fn is_rotated_right(matrix: &[Vec<Id>]) -> bool {
    for (i, row) in matrix.iter().enumerate() {
        for (j, element) in row.iter().enumerate() {
            if *element != 1 {
                continue;
            }

            let second = (
                i.cast_signed() + DELTA_SECOND.0,
                j.cast_signed() + DELTA_SECOND.1,
            );
            let second = matrix
                .get(second.0.cast_unsigned())
                .and_then(|row| row.get(second.1.cast_unsigned()));
            if !matches!(second, Some(2)) {
                continue;
            }

            let third = (
                i.cast_signed() + DELTA_THIRD.0,
                j.cast_signed() + DELTA_THIRD.1,
            );
            let third = matrix
                .get(third.0.cast_unsigned())
                .and_then(|row| row.get(third.1.cast_unsigned()));
            if !matches!(third, Some(3)) {
                continue;
            }

            return true;
        }
    }

    false
}

fn rotate_90_clockwise(matrix: &mut [Vec<Id>]) -> Result<(), Error> {
    let n = matrix.len();
    if n == 0 {
        return Ok(());
    }

    // Transpose
    for i in 0..n {
        for j in (i + 1)..n {
            let (top, bottom) = matrix.split_at_mut(j);
            std::mem::swap(
                top.get_mut(i)
                    .and_then(|row| row.get_mut(j))
                    .ok_or(Error::IndexOutOfBounds(i, j))?,
                bottom
                    .get_mut(0)
                    .and_then(|row| row.get_mut(i))
                    .ok_or(Error::IndexOutOfBounds(0, i))?,
            );
        }
    }

    // Reverse each row
    for row in matrix.iter_mut() {
        row.reverse();
    }

    Ok(())
}

fn build_array(map: &Map, corners: &[Id]) -> Result<Vec<Vec<Id>>, Error> {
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
    let mut second_edge = bfs(map, *second_corner, *fourth_corner);

    let edge_size = first_edge.len();
    assert_eq!(edge_size, second_edge.len());

    let mut third_edge = bfs(
        map,
        *first_edge.first().ok_or(Error::IndexOfEdgeElement(0))?,
        *second_edge.first().ok_or(Error::IndexOfEdgeElement(0))?,
    );
    if third_edge.len() != edge_size {
        second_edge.reverse();
        third_edge = bfs(
            map,
            *first_edge.first().ok_or(Error::IndexOfEdgeElement(0))?,
            *second_edge.first().ok_or(Error::IndexOfEdgeElement(0))?,
        );
    }
    assert_eq!(third_edge.len(), edge_size);

    let mut array_map: Vec<Vec<Id>> = Vec::with_capacity(edge_size);
    let mut first_row = Vec::with_capacity(edge_size);
    for id in third_edge {
        first_row.push(id);
    }
    array_map.push(first_row);

    for i in 1..edge_size {
        let row = bfs(
            map,
            *first_edge.get(i).ok_or(Error::IndexOfEdgeElement(i))?,
            *second_edge.get(i).ok_or(Error::IndexOfEdgeElement(i))?,
        );
        array_map.push(row);
    }

    Ok(array_map)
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
    fn example_array_map() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

        let map = parse_input(input).unwrap();
        let corners = find_corners(&map);

        let mut actual = build_array(&map, &corners).unwrap();
        let expected = vec![vec![4, 9, 2], vec![1, 6, 5], vec![3, 8, 7]];
        if actual == expected {
            return;
        }

        dbg!(&actual);
        let mut is_equal = false;
        for _ in 1..4 {
            rotate_90_clockwise(&mut actual);
            dbg!(&actual);

            if actual == expected {
                is_equal = true;
                break;
            }
        }

        for row in &mut actual {
            row.reverse();
        }
        if actual == expected {
            return;
        }
        for _ in 1..4 {
            rotate_90_clockwise(&mut actual);
            dbg!(&actual);

            if actual == expected {
                is_equal = true;
                break;
            }
        }

        assert!(is_equal);
    }
}
