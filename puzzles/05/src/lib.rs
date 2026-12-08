pub mod puzzle05a;
pub mod puzzle05b;

pub mod button;
pub mod screen;

use std::collections::HashMap;

pub use button::Button;
pub use screen::Screen;

#[derive(Debug)]
struct ScreenNode {
    screen: Screen,

    /// maps button press to the *index* in the graph's array of the destination screen
    edges: HashMap<Button, usize>,
}

impl ScreenNode {
    fn new(screen: Screen) -> Self {
        Self {
            screen,
            edges: HashMap::default(),
        }
    }

    fn add_edge(&mut self, button: Button, dest: usize) {
        self.edges.insert(button, dest);
    }
}

#[derive(Debug)]
struct ScreenGraph {
    nodes: Vec<ScreenNode>,
}

impl Default for ScreenGraph {
    fn default() -> Self {
        let nodes = Vec::from([ScreenNode::new(Screen::default())]);
        Self { nodes }
    }
}

impl ScreenGraph {
    /// returns the index of the new node
    fn add_node(&mut self, node: ScreenNode) -> usize {
        self.nodes.push(node);
        self.nodes.len() - 1
    }

    pub fn screens(&self) -> impl Iterator<Item = &Screen> {
        self.nodes.iter().map(|node| &node.screen)
    }

    pub fn build_limited(buttons: &[Button], max_depth: usize) -> Self {
        let mut graph = Self::default();

        Self::build_helper(&mut graph, buttons, 0, Some(max_depth));

        graph
    }

    /// `depth` is also used as a flag for whether we should not search edges from a node that have
    /// already been searched (which is needed for the "unlimited" build)
    fn build_helper(graph: &mut Self, buttons: &[Button], node_idx: usize, depth: Option<usize>) {
        if depth == Some(0) {
            return;
        }

        // starting from the given node, get the result of pressing each button.
        // for each resulting screen (ie. node), either add a new node (+edge) if the node has not
        // been seen before, or add a new edge if the node already exists
        // then recurse into the destination node

        for button in buttons {
            if depth.is_none() && graph.nodes[node_idx].edges.contains_key(button) {
                continue;
            }

            let dest = graph.nodes[node_idx].screen.press(button);

            let dest_idx =
                if let Some(dest_idx) = graph.nodes.iter().position(|node| node.screen == dest) {
                    graph.nodes[node_idx].edges.insert(*button, dest_idx);
                    dest_idx
                } else {
                    let new_node = ScreenNode::new(dest);
                    let new_node_idx = graph.add_node(new_node);
                    graph.nodes[node_idx].add_edge(*button, new_node_idx);
                    new_node_idx
                };

            if let Some(depth) = depth {
                Self::build_helper(graph, buttons, dest_idx, Some(depth - 1));
            }
        }
    }

    /// build the graph by pressing buttons as many times as possible.
    /// due to the constraint that numbers can't go above 9999, this is guaranteed
    /// to eventually terminate
    pub fn build_unlimited(buttons: &[Button]) -> Self {
        let mut graph = Self::default();

        // NOTE: graph.nodes.len() starts at 1;
        let mut last_size = 0;

        // keep applying every button to every node until the graph stops growing
        while graph.nodes.len() != last_size {
            last_size = graph.nodes.len();
            // println!("graph size: {last_size}");

            for node_idx in 0..last_size {
                Self::build_helper(&mut graph, buttons, node_idx, None);
            }
        }

        graph
    }
}
