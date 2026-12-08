use std::collections::HashSet;

use itertools::Itertools;

pub mod puzzle06a;
pub mod puzzle06b;

#[derive(Debug)]
pub struct Node {
    value: u32,

    /// refers to neighbors by index in the graph
    edges: Vec<usize>,
}

impl Node {
    fn new(value: u32) -> Self {
        Self {
            value,
            edges: Vec::new(),
        }
    }

    fn add_edge(&mut self, idx: usize) {
        self.edges.push(idx);
    }

    pub fn value(&self) -> u32 {
        self.value
    }
}

#[derive(Debug)]
pub struct Graph {
    nodes: Vec<Node>,
}

impl Graph {
    pub fn parse(input: &str) -> Self {
        // parse lines into a temporary data format
        // then create all the nodes, then all the edges
        let data: Vec<(u32, Vec<u32>)> = input
            .lines()
            .map(|line| {
                let (first, rest) = line.split_once('-').expect("split line at hyphen");
                let node_val = first.parse().expect("parse node val");
                let neighbor_vals = rest
                    .split(',')
                    .map(|s| s.parse().expect("parse neighbor val"))
                    .collect();
                (node_val, neighbor_vals)
            })
            .collect();

        let mut nodes = HashSet::new();

        for (v, nbrs) in &data {
            nodes.insert(*v);
            for v in nbrs {
                nodes.insert(*v);
            }
        }

        let mut nodes: Vec<Node> = nodes.into_iter().map(Node::new).collect();

        for (v, neighbors) in data.into_iter() {
            let node_idx = nodes.iter().position(|n| n.value == v).expect("find node");

            for nbr_val in neighbors {
                let (nbr_idx, nbr) = nodes
                    .iter_mut()
                    .enumerate()
                    .find(|(_, n)| n.value == nbr_val)
                    .expect("find neighbor node");

                nbr.add_edge(node_idx);
                nodes[node_idx].add_edge(nbr_idx);
            }
        }

        Self { nodes }
    }

    fn get_center_node(&self) -> &Node {
        // strat: find the corners, then compute minimal distances
        // from every other node to the set of corners.
        // the node with the biggest min distance is in the center

        let corner_indices: Vec<usize> = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.edges.len() == 2)
            .map(|(idx, _)| idx)
            .collect();

        assert_eq!(corner_indices.len(), 4);

        // idx -> distance
        let mut distances: Vec<usize> = vec![usize::MAX; self.nodes.len()];

        for corner_idx in corner_indices {
            self.explore(corner_idx, 0, &mut distances);
        }

        let max_idx = distances.iter().position_max().expect("has max distance");
        &self.nodes[max_idx]
    }

    /// recursively branches out from a starting node and computes min distances. stops if it
    /// finds a node with a smaller distance
    fn explore(&self, start_idx: usize, distance: usize, distances: &mut [usize]) {
        if distances[start_idx] <= distance {
            return;
        } else {
            distances[start_idx] = distance;
        }

        for nbr_idx in &self.nodes[start_idx].edges {
            self.explore(*nbr_idx, distance + 1, distances);
        }
    }
}
