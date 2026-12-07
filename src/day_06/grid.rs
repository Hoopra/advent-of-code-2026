use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

#[derive(Debug)]
struct GridNode {
    name: usize,
    connections: HashSet<usize>,
}

impl PartialEq for GridNode {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for GridNode {}

impl PartialOrd for GridNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.connections.len().partial_cmp(&other.connections.len())
    }
}

impl Ord for GridNode {
    fn cmp(&self, other: &Self) -> Ordering {
        self.connections.len().cmp(&other.connections.len())
    }
}

impl GridNode {
    pub fn from_string(input: &str) -> Self {
        let mut components = input.split("-");
        let name = components.next().unwrap().to_string().parse().unwrap();

        let connections = components
            .next()
            .unwrap()
            .split(",")
            .map(|entry| entry.parse().unwrap())
            .collect();

        Self { name, connections }
    }
}

impl GridNode {
    fn connects_to(&self, name: &usize) -> bool {
        self.connections.iter().any(|connection| connection == name)
    }
}

#[derive(Debug)]
pub struct Grid {
    nodes: HashMap<usize, HashSet<usize>>,
}

fn normalise_nodes(nodes: Vec<GridNode>) -> HashMap<usize, HashSet<usize>> {
    let mut result = HashMap::new();

    let mut all_nodes = HashSet::new();

    for node in nodes.iter() {
        let GridNode { name, connections } = node;

        all_nodes.insert(name);
        for name in connections {
            all_nodes.insert(name);
        }
    }

    for name in all_nodes.iter() {
        let mut connections = HashSet::new();

        for node in &nodes {
            let GridNode {
                name: node_name,
                connections: node_connections,
            } = node;

            if &node_name == name {
                for connection in node_connections.iter() {
                    connections.insert(*connection);
                }
            } else if node.connects_to(&name) {
                connections.insert(node.name);
            }
        }

        result.insert(**name, connections);
    }

    result
}

impl Grid {
    pub fn from_string(input: &str) -> Self {
        let nodes = input.lines().map(GridNode::from_string).collect();

        Self {
            nodes: normalise_nodes(nodes),
        }
    }
}

impl Grid {
    pub fn find_center(mut self) -> usize {
        loop {
            let nodes = self.nodes.clone();

            for (name, connections) in nodes.iter() {
                if connections.len() < 4 {
                    self.nodes.remove(name);
                }
            }

            if self.nodes.len() == 1 {
                break;
            }

            let nodes = self.nodes.clone();

            for (name, connections) in nodes.iter() {
                let mut new_connections: HashSet<usize> = HashSet::new();

                for connection in connections {
                    if self.nodes.contains_key(connection) {
                        new_connections.insert(*connection);
                    }
                }

                self.nodes.insert(*name, new_connections);
            }
        }

        *self.nodes.keys().next().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs_grid() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

        let grid = Grid::from_string(input);
        let connections = grid.nodes.get(&6).unwrap();
        assert_eq!(connections.len(), 4);
    }

    #[test]
    fn finds_grid_center() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

        let grid = Grid::from_string(input);
        assert_eq!(grid.find_center(), 6);
    }
}
