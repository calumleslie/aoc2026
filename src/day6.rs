use std::{
    collections::{HashMap, HashSet, VecDeque},
    error::Error,
    fs,
    str::FromStr,
};

use crate::vec2d::Vec2D;

/// Stores an undirected graphs with no edge metadata
/// by storing both directions of each adjacency in ordered
/// vectors
struct UndirectedGraph {
    small_large: Vec<(u32, u32)>,
    large_small: Vec<(u32, u32)>,
}

/// Represents an orientation of the grid represented by a graph.
/// If the graph does not represent a grid, this will be fairly
/// nonsensical. We store the edges of the perimeter by the list
/// of nodes they each hold (they are not guaranteed to be in the
/// right order).
struct Orientation {
    graph: UndirectedGraph,
    /// top-left -> bottom-left
    left: Vec<u32>,
    /// top-right -> bottom-right
    right: Vec<u32>,
    /// top-left -> top-right
    top: Vec<u32>,
    /// bottom-left -> bottom-right
    bottom: Vec<u32>,
}

pub fn part1() -> Result<u32, Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day6.txt")?;
    let graph = UndirectedGraph::parse(input.lines());

    Ok(find_middle(&graph))
}

pub fn part2() -> Result<Vec2D, Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day6.txt")?;
    let grid = Orientation::from(UndirectedGraph::parse(input.lines()));

    let (oriented, offset) = orient_grid(
        grid,
        &[
            (1, (47, 30).into()),
            (2, (29, 59).into()),
            (3, (56, 35).into()),
        ],
    );

    Ok(oriented.locate(2026) + offset)
}

fn nearest_depth(depth_map: &HashMap<u32, usize>, allowed_nodes: &Vec<u32>) -> usize {
    let nearest = allowed_nodes
        .iter()
        .min_by_key(|node| depth_map[node])
        .unwrap();

    depth_map[nearest]
}

fn find_edge(graph: &UndirectedGraph, perimeter: &HashSet<u32>, from: u32, to: u32) -> Vec<u32> {
    let paths = graph.walk(
        &[from],
        |node| perimeter.contains(&node),
        |node| node == from || !is_corner(graph, node),
    );

    paths[&to].clone()
}

fn find_adjacent_corners(graph: &UndirectedGraph, perimeter: &HashSet<u32>, from: u32) -> [u32; 2] {
    assert!(is_corner(graph, from));

    let paths = graph.walk(
        &[from],
        |node| perimeter.contains(&node),
        |node| node == from || !is_corner(graph, node),
    );

    let mut found = paths
        .keys()
        .filter(|found| **found != from && is_corner(graph, **found))
        .copied();

    // If we find more than 2, well, shit
    [found.next().unwrap(), found.next().unwrap()]
}

fn adjacent_slice(overall: &[(u32, u32)], from: u32) -> &[(u32, u32)] {
    let start = match overall.binary_search(&(from, 0)) {
        Ok(idx) => idx,
        Err(idx) => idx,
    };
    let end = match overall.binary_search(&(from + 1, 0)) {
        Ok(idx) => idx,
        Err(idx) => idx,
    };

    &overall[start..end]
}

fn small_large(one: u32, two: u32) -> (u32, u32) {
    if one < two { (one, two) } else { (two, one) }
}

fn parse_line(line: &str) -> impl Iterator<Item = (u32, u32)> {
    let (source_str, targets_str) = line.split_at(line.find('-').unwrap());

    let source = u32::from_str(source_str).unwrap();

    targets_str[1..]
        .split(',')
        .map(|target_str| u32::from_str(target_str).unwrap())
        .map(move |target| (source, target))
}

fn orient_grid(edges: Orientation, fixed: &[(u32, Vec2D)]) -> (Orientation, Vec2D) {
    let mut edges = edges;
    let mut rotations = 0;

    while rotations < 4 {
        // Honestly I am not sure if all of these are needed

        // Plain
        if let Some(offset) = find_coherent_offset(&edges, fixed) {
            return (edges, offset);
        }

        // A flipped
        edges = edges.flip_a();
        if let Some(offset) = find_coherent_offset(&edges, fixed) {
            return (edges, offset);
        }

        // Both flipped
        edges = edges.flip_b();
        if let Some(offset) = find_coherent_offset(&edges, fixed) {
            return (edges, offset);
        }

        // B flipped
        edges = edges.flip_a();
        if let Some(offset) = find_coherent_offset(&edges, fixed) {
            return (edges, offset);
        }

        edges = edges.flip_b();

        rotations += 1;
        edges = edges.rotate();
    }

    panic!("Didn't find an orientation to work with all fixed points");
}

/// Assumes that each fixed point is at its provided coordinate and figures out where
/// the grid top-left is based on this. If this is the same for all points, it is
/// returned. If it differs, the fixed points are not coherent with one another and
/// None is returned
fn find_coherent_offset(edges: &Orientation, fixed: &[(u32, Vec2D)]) -> Option<Vec2D> {
    let offsets: Vec<_> = fixed
        .iter()
        .map(|(node, target_location)| {
            let actual_location = edges.locate(*node);

            *target_location - actual_location
        })
        .collect();

    // All the offsets should be the same
    let offset = offsets[0];
    if offsets.iter().all(|o| *o == offset) {
        Some(offset)
    } else {
        None
    }
}

fn is_corner(graph: &UndirectedGraph, node: u32) -> bool {
    graph.adjacent(node).count() == 2
}

fn is_edge_node(graph: &UndirectedGraph, node: u32) -> bool {
    graph.adjacent(node).count() < 4
}

fn find_middle(graph: &UndirectedGraph) -> u32 {
    let nodes = graph.nodes();

    let corners: Vec<_> = nodes
        .iter()
        .filter(|node| graph.adjacent(**node).count() == 2)
        .copied()
        .collect();

    assert_eq!(corners.len(), 4);

    let depth_map = depth_map_from(graph, &corners);

    let (middle, _) = depth_map.iter().max_by_key(|(_, depth)| *depth).unwrap();
    *middle
}

fn depth_map_from(graph: &UndirectedGraph, sources: &[u32]) -> HashMap<u32, usize> {
    assert!(!sources.is_empty());

    let paths = graph.walk(sources, |_| true, |_| true);

    let mut depth_map: HashMap<u32, usize> = HashMap::new();
    paths.iter().for_each(|(node, path)| {
        depth_map.insert(*node, path.len() - 1);
    });

    depth_map
}

impl UndirectedGraph {
    fn new() -> Self {
        Self {
            small_large: vec![],
            large_small: vec![],
        }
    }

    /// Note this value is not cached
    fn nodes(&self) -> HashSet<u32> {
        self.iter().flat_map(|(from, to)| [from, to]).collect()
    }

    fn parse<'a>(lines: impl Iterator<Item = &'a str>) -> Self {
        let mut graph = Self::new();

        lines
            .flat_map(parse_line)
            .for_each(|(from, to)| graph.add(from, to));

        graph
    }

    fn add(&mut self, from: u32, to: u32) {
        let sl = small_large(from, to);
        let ls = (sl.1, sl.0);

        let search_result = self.small_large.binary_search(&sl);
        if let Err(idx) = search_result {
            self.small_large.insert(idx, sl);
        }

        let search_result = self.large_small.binary_search(&ls);
        if let Err(idx) = search_result {
            self.large_small.insert(idx, ls);
        }
    }

    fn iter(&self) -> impl Iterator<Item = (u32, u32)> {
        self.small_large.iter().copied()
    }

    fn adjacent(&self, from: u32) -> impl Iterator<Item = u32> {
        let sl_slice = adjacent_slice(&self.small_large, from);
        let ls_slice = adjacent_slice(&self.large_small, from);

        sl_slice.iter().chain(ls_slice.iter()).map(|(_, to)| *to)
    }

    /// Walks the graph starting at the nodes in "from", generating a min
    /// path to every other node.
    ///
    /// `can_enter` defines which nodes the system can traverse into. This
    /// effectively filters the graph.
    ///
    /// `can_leave` defines which nodes the system can traverse out from.
    /// This is mostly useful to avoid traversing too far.
    fn walk<E, S>(&self, from: &[u32], can_enter: E, can_leave: S) -> HashMap<u32, Vec<u32>>
    where
        E: Fn(u32) -> bool,
        S: Fn(u32) -> bool,
    {
        let mut paths: HashMap<u32, Vec<u32>> = HashMap::new();
        let mut to_do: VecDeque<u32> = VecDeque::new();

        for f in from {
            paths.insert(*f, vec![*f]);
            to_do.push_back(*f);
        }

        while let Some(node) = to_do.pop_front() {
            if !can_leave(node) {
                continue;
            }

            let path = paths.get(&node).unwrap().clone();

            self.adjacent(node).for_each(|adj| {
                if !can_enter(adj) {
                    return;
                }

                paths.entry(adj).or_insert_with(|| {
                    to_do.push_back(adj);
                    let mut new_path = path.clone();
                    new_path.push(adj);
                    new_path
                });
            });
        }

        paths
    }
}

impl Orientation {
    fn from(graph: UndirectedGraph) -> Self {
        let nodes = graph.nodes();

        let perimeter: HashSet<_> = nodes
            .iter()
            .filter(|node| is_edge_node(&graph, **node))
            .copied()
            .collect();

        // Find the corners, A1B1 is an arbitrary one and the others are
        // defined relative to it
        let top_left = *nodes
            .iter()
            .filter(|node| is_corner(&graph, **node))
            .next()
            .unwrap();

        let [top_right, bottom_left] = find_adjacent_corners(&graph, &perimeter, top_left);
        let [other1, other2] = find_adjacent_corners(&graph, &perimeter, top_right);
        let bottom_right = if top_right == other1 { other2 } else { other1 };

        let left = find_edge(&graph, &perimeter, top_left, top_right);
        let right = find_edge(&graph, &perimeter, bottom_left, bottom_right);
        let top = find_edge(&graph, &perimeter, top_left, bottom_left);
        let bottom = find_edge(&graph, &perimeter, top_right, bottom_right);

        Self {
            graph: graph,
            left,
            right,
            top,
            bottom,
        }
    }

    fn flip_a(self) -> Self {
        Self {
            graph: self.graph,
            left: self.right,
            right: self.left,
            top: self.top,
            bottom: self.bottom,
        }
    }

    fn flip_b(self) -> Self {
        Self {
            graph: self.graph,
            left: self.left,
            right: self.right,
            top: self.bottom,
            bottom: self.top,
        }
    }

    // Rotates 90 degrees "clockwise" if you think of A1 as left and B1 as top
    fn rotate(self) -> Self {
        Self {
            graph: self.graph,
            left: self.bottom,
            top: self.left,
            right: self.top,
            bottom: self.right,
        }
    }

    /// Finds the location of a node in the coordinate space of the current
    /// grid orientation. Works by finding the distance to the closest point
    /// on each of the min edges (a1, b1).
    fn locate(&self, node: u32) -> Vec2D {
        let depth_map = depth_map_from(&self.graph, &[node]);

        let a = nearest_depth(&depth_map, &self.left);
        let b = nearest_depth(&depth_map, &self.top);

        Vec2D::new(a as i64, b as i64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn parse_example() {
        let graph = UndirectedGraph::parse(EXAMPLE.lines());
        let edges: Vec<_> = graph.iter().collect();

        assert_eq!(
            edges,
            vec![
                (1, 3),
                (1, 4),
                (1, 6),
                (2, 5),
                (2, 9),
                (3, 8),
                (4, 9),
                (5, 6),
                (5, 7),
                (6, 8),
                (6, 9),
                (7, 8),
            ]
        );

        assert_adjacency(&graph, 1, &[3, 4, 6]);
        assert_adjacency(&graph, 2, &[5, 9]);
        assert_adjacency(&graph, 3, &[1, 8]);
        assert_adjacency(&graph, 4, &[1, 9]);
        assert_adjacency(&graph, 5, &[2, 6, 7]);
        assert_adjacency(&graph, 6, &[1, 5, 8, 9]);
        assert_adjacency(&graph, 7, &[5, 8]);
        assert_adjacency(&graph, 8, &[3, 6, 7]);
        assert_adjacency(&graph, 9, &[2, 4, 6]);
    }

    #[test]
    fn find_middle_example() {
        let graph = UndirectedGraph::parse(EXAMPLE.lines());
        let middle = find_middle(&graph);

        assert_eq!(middle, 6);
    }

    #[test]
    #[ignore]
    fn lols() {
        let edges = Orientation::from(UndirectedGraph::parse(EXAMPLE.lines()));

        let (oriented, offset) = orient_grid(
            edges,
            &[
                (1, (11, 20).into()),
                (2, (10, 22).into()),
                (3, (12, 20).into()),
            ],
        );

        let answer = oriented.locate(7) + offset;

        assert_eq!(answer, (12, 22).into())
    }

    fn assert_adjacency(graph: &UndirectedGraph, from: u32, tos: &[u32]) {
        let mut expected = tos.to_vec();
        expected.sort();

        let mut actual: Vec<_> = graph.adjacent(from).collect();
        actual.sort();

        assert_eq!(expected, actual, "adjacent to {from}");
    }
}
