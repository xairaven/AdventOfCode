use crate::ProjectError;
use crate::days::day10::errors::Day10Error;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

// Answer: 32281804800

pub fn process(input: &str) -> Result<String, ProjectError> {
    let regions = parse_input(input)?;
    let graphs = build_graphs(&regions)?;
    let result = get_result(&graphs)?;

    Ok(result.to_string())
}

type Error = Day10Error;
type Region = Vec<Vec<Cell>>;

fn get_result(graphs: &[Vec<Graph>]) -> Result<usize, Error> {
    let mut result = 1;

    for region_graphs in graphs {
        let mut sum = 0;

        for graph in region_graphs {
            let robots: Vec<Vertex> = graph
                .vertices
                .iter()
                .filter(|vertex| vertex.is_robot())
                .copied()
                .collect();
            let shelters: Vec<Vertex> = graph
                .vertices
                .iter()
                .filter(|vertex| vertex.is_shelter())
                .copied()
                .collect();

            if robots.is_empty() {
                continue;
            }

            // build distance matrix between each robot and each shelter
            let mut distances: Vec<Vec<Option<usize>>> = Vec::with_capacity(robots.len());
            for &robot in &robots {
                let mut row = Vec::with_capacity(shelters.len());
                for &shelter in &shelters {
                    let dist = graph.shortest_path(robot, shelter).map(|(cost, _)| cost);
                    row.push(dist);
                }
                distances.push(row);
            }

            let mut memo: HashMap<(usize, usize), Option<usize>> = HashMap::new();
            let instructions = min_assignment_cost(0, 0, &distances, &mut memo)
                .ok_or(Error::PathNotFound)?;

            sum += instructions;
        }

        result *= sum;
    }

    Ok(result)
}

fn min_assignment_cost(
    robot_idx: usize, used_mask: usize, distances: &[Vec<Option<usize>>],
    memo: &mut HashMap<(usize, usize), Option<usize>>,
) -> Option<usize> {
    if robot_idx == distances.len() {
        return Some(0);
    }

    if let Some(&cached) = memo.get(&(robot_idx, used_mask)) {
        return cached;
    }

    let mut best: Option<usize> = None;
    for (shelter_idx, &dist) in distances.get(robot_idx)?.iter().enumerate() {
        if (used_mask & (1 << shelter_idx)) != 0 {
            continue;
        }

        if let Some(d) = dist
            && let Some(rest) = min_assignment_cost(
                robot_idx + 1,
                used_mask | (1 << shelter_idx),
                distances,
                memo,
            )
        {
            let total = d + rest;
            best = Some(best.map_or(total, |b| b.min(total)));
        }
    }

    memo.insert((robot_idx, used_mask), best);
    best
}

fn build_graphs(regions: &[Region]) -> Result<Vec<Vec<Graph>>, Error> {
    let mut graphs: Vec<Vec<Graph>> = vec![];

    for region in regions {
        let mut region_graphs = vec![];
        let mut map: HashMap<(usize, usize), Vertex> = HashMap::new();

        for (i, row) in region.iter().enumerate() {
            for (j, cell) in row.iter().enumerate() {
                let vertex = if matches!(cell, Cell::Robot) {
                    Vertex::robot((i, j))
                } else if matches!(cell, Cell::Shelter) {
                    Vertex::shelter((i, j))
                } else if matches!(cell, Cell::Path) {
                    Vertex::path((i, j))
                } else {
                    continue;
                };

                map.insert((i, j), vertex);
            }
        }

        let mut is_empty = map.is_empty();
        while !is_empty {
            let random_vertex = *map.values().next().ok_or(Error::VertexNotFound)?;
            let graph = build_graph(&map, random_vertex)?;
            for vertex in &graph.vertices {
                map.remove(&vertex.id);
            }
            region_graphs.push(graph);
            is_empty = map.is_empty();
        }

        graphs.push(region_graphs);
    }

    Ok(graphs)
}

fn build_graph(
    map: &HashMap<(usize, usize), Vertex>, start: Vertex,
) -> Result<Graph, Error> {
    let mut visited: HashSet<(usize, usize)> = HashSet::from([start.id]);
    let mut queue = VecDeque::from([start.id]);

    let mut graph = Graph {
        vertices: vec![start],
        edges: vec![],
    };

    while let Some((current_i, current_j)) = queue.pop_front() {
        let current_vertex = *map
            .get(&(current_i, current_j))
            .ok_or(Error::VertexNotFound)?;

        for next in [
            (current_i, current_j - 1),
            (current_i, current_j + 1),
            (current_i - 1, current_j),
            (current_i + 1, current_j),
        ] {
            if visited.insert(next)
                && let Some(next_vertex) = map.get(&next)
            {
                let weight = 1;
                let edge = Edge {
                    weight,
                    from: current_vertex,
                    to: *next_vertex,
                };
                let another_edge = Edge {
                    weight,
                    from: *next_vertex,
                    to: current_vertex,
                };

                graph.vertices.push(*next_vertex);
                graph.edges.push(edge);
                graph.edges.push(another_edge);

                queue.push_back(next);
            }
        }
    }

    Ok(graph)
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
struct Vertex {
    id: (usize, usize),
    kind: Cell,
}

impl Vertex {
    const fn path(coordinates: (usize, usize)) -> Self {
        Self {
            id: coordinates,
            kind: Cell::Path,
        }
    }

    const fn robot(coordinates: (usize, usize)) -> Self {
        Self {
            id: coordinates,
            kind: Cell::Robot,
        }
    }

    const fn shelter(coordinates: (usize, usize)) -> Self {
        Self {
            id: coordinates,
            kind: Cell::Shelter,
        }
    }

    const fn is_robot(&self) -> bool {
        matches!(self.kind, Cell::Robot)
    }

    const fn is_shelter(&self) -> bool {
        matches!(self.kind, Cell::Shelter)
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct Edge {
    weight: usize,
    from: Vertex,
    to: Vertex,
}

#[derive(Debug, PartialEq, Eq)]
struct Graph {
    pub vertices: Vec<Vertex>,
    pub edges: Vec<Edge>,
}

// Helper struct to turn Rust's max-heap `BinaryHeap` into a min-heap by cost
#[derive(Copy, Clone, Eq, PartialEq)]
struct State {
    cost: usize,
    vertex: Vertex,
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        // Flip ordering so the lowest cost has the highest priority
        other
            .cost
            .cmp(&self.cost)
            .then_with(|| self.vertex.id.cmp(&other.vertex.id))
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Graph {
    /// Finds the shortest path from `start` to `goal`.
    /// Returns `Some((total_cost, path_of_vertices))` if reachable, or `None` otherwise.
    pub fn shortest_path(
        &self, start: Vertex, goal: Vertex,
    ) -> Option<(usize, Vec<Vertex>)> {
        let mut distances: HashMap<Vertex, usize> = HashMap::new();
        let mut previous: HashMap<Vertex, Vertex> = HashMap::new();
        let mut heap = BinaryHeap::new();

        // Build an adjacency list from the edge list for O(1) neighbor lookups
        let mut adj: HashMap<Vertex, Vec<&Edge>> = HashMap::new();
        for edge in &self.edges {
            adj.entry(edge.from).or_default().push(edge);
        }

        distances.insert(start, 0);
        heap.push(State {
            cost: 0,
            vertex: start,
        });

        while let Some(State { cost, vertex }) = heap.pop() {
            // Reached the destination; reconstruct and return the path
            if vertex == goal {
                let mut path = Vec::new();
                let mut current = goal;
                while let Some(&prev) = previous.get(&current) {
                    path.push(current);
                    current = prev;
                }
                path.push(start);
                path.reverse();
                return Some((cost, path));
            }

            // Skip if we already found a better path to this vertex
            if let Some(&best) = distances.get(&vertex)
                && cost > best
            {
                continue;
            }

            // Relax all outgoing edges
            if let Some(neighbors) = adj.get(&vertex) {
                for edge in neighbors {
                    let next_cost = cost + edge.weight;
                    let is_shorter = match distances.get(&edge.to) {
                        Some(&current_best) => next_cost < current_best,
                        None => true,
                    };

                    if is_shorter {
                        distances.insert(edge.to, next_cost);
                        previous.insert(edge.to, vertex);
                        heap.push(State {
                            cost: next_cost,
                            vertex: edge.to,
                        });
                    }
                }
            }
        }

        None
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
enum Cell {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl TryFrom<char> for Cell {
    type Error = Day10Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Self::Path),
            '#' => Ok(Self::Crystal),
            '@' => Ok(Self::Robot),
            'S' => Ok(Self::Shelter),
            _ => Err(Error::UnknownSymbol(value)),
        }
    }
}

fn parse_input(input: &str) -> Result<Vec<Region>, Error> {
    let mut regions = Vec::new();

    let mut region = Vec::new();
    let lines: Vec<&str> = input.lines().collect();
    for line in lines {
        if line.trim().is_empty() {
            let region = std::mem::take(&mut region);
            regions.push(region);
            continue;
        }

        let mut row = Vec::new();
        for symbol in line.chars() {
            let cell = Cell::try_from(symbol)?;
            row.push(cell);
        }
        region.push(row);
    }
    regions.push(region);

    Ok(regions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_01() {
        let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

        let actual = process(input).unwrap();
        let expected = "48384".to_string();

        assert_eq!(actual, expected);
    }
}
