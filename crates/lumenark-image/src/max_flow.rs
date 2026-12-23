//! Splits a grid of pixels into two parts where that costs least.
//!
//! This is the algorithm of Boykov and Kolmogorov ("An Experimental Comparison of
//! Min-Cut/Max-Flow Algorithms for Energy Minimization in Vision", 2004). Two search
//! trees grow from the source and the sink. Where they meet, flow is sent until
//! nothing more fits through.

use std::collections::VecDeque;

/// Neighbors of a pixel. The opposite of direction `d` is `d ^ 1`.
pub const DIRECTIONS: [[i32; 2]; 8] = [
    [1, 0],
    [-1, 0],
    [0, 1],
    [0, -1],
    [1, 1],
    [-1, -1],
    [1, -1],
    [-1, 1],
];

#[derive(Clone, Copy, PartialEq)]
enum Tree {
    Free,
    Source,
    Sink,
}

#[derive(Clone, Copy, PartialEq)]
enum Parent {
    None,
    /// The source or the sink itself.
    Terminal,
    /// The neighbor in this direction.
    Neighbor(u8),
}

#[derive(Clone, Copy)]
struct Node {
    /// What still fits: from the source if positive, to the sink if negative.
    terminal: f32,
    /// What still fits to each neighbor.
    neighbors: [f32; 8],
    tree: Tree,
    parent: Parent,
    is_active: bool,
    /// Steps to the terminal, valid for the time it was measured at.
    distance: u32,
    measured_at: u32,
}

/// A grid with capacities between neighbors, and to the source and sink.
pub struct Grid {
    width: usize,
    nodes: Vec<Node>,
    active: VecDeque<usize>,
    orphans: VecDeque<usize>,
    time: u32,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        let node = Node {
            terminal: 0.0,
            neighbors: [0.0; 8],
            tree: Tree::Free,
            parent: Parent::None,
            is_active: false,
            distance: 0,
            measured_at: 0,
        };
        Self {
            width,
            nodes: vec![node; width * height],
            active: VecDeque::new(),
            orphans: VecDeque::new(),
            time: 0,
        }
    }

    /// Set how much a pixel prefers the source (positive) or the sink (negative).
    pub fn set_terminal(&mut self, index: usize, preference: f32) {
        self.nodes[index].terminal = preference;
    }

    /// Set the cost of separating a pixel from its neighbor in a direction, both ways.
    pub fn connect(&mut self, index: usize, direction: usize, cost: f32) {
        if let Some(other) = self.neighbor(index, direction) {
            self.nodes[index].neighbors[direction] = cost;
            self.nodes[other].neighbors[direction ^ 1] = cost;
        }
    }

    pub fn neighbor(&self, index: usize, direction: usize) -> Option<usize> {
        let [across, down] = DIRECTIONS[direction];
        let x = (index % self.width).checked_add_signed(across as isize)?;
        let y = (index / self.width).checked_add_signed(down as isize)?;
        (x < self.width && y < self.nodes.len() / self.width).then_some(y * self.width + x)
    }

    /// Whether each pixel belongs to the source.
    pub fn cut(mut self) -> Vec<bool> {
        for index in 0..self.nodes.len() {
            let node = &mut self.nodes[index];
            if node.terminal != 0.0 {
                node.tree = if node.terminal > 0.0 {
                    Tree::Source
                } else {
                    Tree::Sink
                };
                node.parent = Parent::Terminal;
                node.distance = 1;
                self.activate(index);
            }
        }
        while let Some(&index) = self.active.front() {
            let meeting = match self.nodes[index].tree {
                Tree::Free => None,
                _ => self.grow(index),
            };
            if let Some((from, direction)) = meeting {
                self.time += 1;
                self.send(from, direction);
                while let Some(orphan) = self.orphans.pop_front() {
                    self.adopt(orphan);
                }
            } else {
                self.active.pop_front();
                self.nodes[index].is_active = false;
            }
        }
        let is_source = |node: &Node| node.tree == Tree::Source;
        self.nodes.iter().map(is_source).collect()
    }

    fn activate(&mut self, index: usize) {
        if !self.nodes[index].is_active {
            self.nodes[index].is_active = true;
            self.active.push_back(index);
        }
    }

    /// What still fits through the edge in the direction of flow, for a tree that
    /// grows from `index` to its neighbor.
    fn outward(&self, index: usize, direction: usize, other: usize) -> f32 {
        match self.nodes[index].tree {
            Tree::Source => self.nodes[index].neighbors[direction],
            _ => self.nodes[other].neighbors[direction ^ 1],
        }
    }

    /// Add neighbors to the tree. Returns an edge from the source tree to the sink tree
    /// if they meet.
    fn grow(&mut self, index: usize) -> Option<(usize, usize)> {
        for direction in 0..8 {
            let Some(other) = self.neighbor(index, direction) else {
                continue;
            };
            if self.outward(index, direction, other) <= 0.0 {
                continue;
            }
            let node = self.nodes[index];
            let neighbor = &mut self.nodes[other];
            if neighbor.tree == Tree::Free {
                neighbor.tree = node.tree;
                neighbor.parent = Parent::Neighbor((direction ^ 1) as u8);
                neighbor.distance = node.distance + 1;
                neighbor.measured_at = node.measured_at;
                self.activate(other);
            } else if neighbor.tree != node.tree {
                return Some(match node.tree {
                    Tree::Source => (index, direction),
                    _ => (other, direction ^ 1),
                });
            } else if neighbor.measured_at <= node.measured_at
                && neighbor.distance > node.distance + 1
            {
                // A shorter way to the terminal.
                neighbor.parent = Parent::Neighbor((direction ^ 1) as u8);
                neighbor.distance = node.distance + 1;
                neighbor.measured_at = node.measured_at;
            }
        }
        None
    }

    /// The edges from a pixel to its terminal, as pixel, direction, and neighbor, and the
    /// pixel at the terminal.
    fn path(&self, mut index: usize) -> (Vec<(usize, usize, usize)>, usize) {
        let mut edges = Vec::new();
        while let Parent::Neighbor(direction) = self.nodes[index].parent {
            let direction = usize::from(direction);
            let Some(next) = self.neighbor(index, direction) else {
                break;
            };
            edges.push((index, direction, next));
            index = next;
        }
        (edges, index)
    }

    /// Send as much as possible through the edge where the trees meet.
    fn send(&mut self, from: usize, direction: usize) {
        let Some(to) = self.neighbor(from, direction) else {
            return;
        };
        let (source_path, source_end) = self.path(from);
        let (sink_path, sink_end) = self.path(to);
        let mut amount = self.nodes[from].neighbors[direction]
            .min(self.nodes[source_end].terminal)
            .min(-self.nodes[sink_end].terminal);
        for (_, direction, next) in &source_path {
            amount = amount.min(self.nodes[*next].neighbors[direction ^ 1]);
        }
        for (index, direction, _) in &sink_path {
            amount = amount.min(self.nodes[*index].neighbors[*direction]);
        }

        self.nodes[from].neighbors[direction] -= amount;
        self.nodes[to].neighbors[direction ^ 1] += amount;
        for (index, direction, next) in source_path {
            self.nodes[index].neighbors[direction] += amount;
            let left = &mut self.nodes[next].neighbors[direction ^ 1];
            *left -= amount;
            if *left <= 0.0 {
                self.abandon(index);
            }
        }
        for (index, direction, next) in sink_path {
            self.nodes[next].neighbors[direction ^ 1] += amount;
            let left = &mut self.nodes[index].neighbors[direction];
            *left -= amount;
            if *left <= 0.0 {
                self.abandon(index);
            }
        }
        self.nodes[source_end].terminal -= amount;
        if self.nodes[source_end].terminal <= 0.0 {
            self.abandon(source_end);
        }
        self.nodes[sink_end].terminal += amount;
        if self.nodes[sink_end].terminal >= 0.0 {
            self.abandon(sink_end);
        }
    }

    fn abandon(&mut self, index: usize) {
        self.nodes[index].parent = Parent::None;
        self.orphans.push_back(index);
    }

    /// Steps from a pixel to its terminal. `None` if it lost the connection.
    fn distance(&mut self, start: usize) -> Option<u32> {
        let mut steps = 0;
        let mut index = start;
        let end = loop {
            let node = &mut self.nodes[index];
            if node.measured_at == self.time {
                break steps + node.distance;
            }
            steps += 1;
            match node.parent {
                Parent::None => return None,
                Parent::Terminal => {
                    node.measured_at = self.time;
                    node.distance = 1;
                    break steps;
                }
                Parent::Neighbor(direction) => {
                    index = self.neighbor(index, usize::from(direction))?;
                }
            }
        };
        // Remember the result for all pixels on the way.
        let mut index = start;
        let mut left = end;
        while self.nodes[index].measured_at != self.time {
            self.nodes[index].measured_at = self.time;
            self.nodes[index].distance = left;
            left -= 1;
            let Parent::Neighbor(direction) = self.nodes[index].parent else {
                break;
            };
            index = self.neighbor(index, usize::from(direction))?;
        }
        Some(end)
    }

    /// Find a new parent for a pixel, or remove it from its tree.
    fn adopt(&mut self, index: usize) {
        let tree = self.nodes[index].tree;
        let mut best: Option<(u32, usize)> = None;
        let mut relatives = [None; 8];
        for (direction, relative) in relatives.iter_mut().enumerate() {
            let neighbor = self.neighbor(index, direction);
            let Some(other) = neighbor.filter(|other| self.nodes[*other].tree == tree) else {
                continue;
            };
            let can_flow = self.outward(other, direction ^ 1, index) > 0.0;
            *relative = Some((other, can_flow));
            if can_flow
                && let Some(distance) = self.distance(other)
                && best.is_none_or(|(shortest, _)| distance < shortest)
            {
                best = Some((distance, direction));
            }
        }
        if let Some((distance, direction)) = best {
            let node = &mut self.nodes[index];
            node.parent = Parent::Neighbor(direction as u8);
            node.measured_at = self.time;
            node.distance = distance + 1;
            return;
        }
        for (direction, relative) in relatives.into_iter().enumerate() {
            let Some((other, can_flow)) = relative else {
                continue;
            };
            if can_flow {
                self.activate(other);
            }
            if self.nodes[other].parent == Parent::Neighbor((direction ^ 1) as u8) {
                self.abandon(other);
            }
        }
        self.nodes[index].tree = Tree::Free;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Simple numbers that look random.
    fn numbers(mut state: u32) -> impl FnMut(u32) -> f32 {
        move |limit| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((state >> 16) % limit) as f32
        }
    }

    /// Compare with every possible way to split a small grid.
    #[test]
    fn test_finds_the_cheapest_cut() {
        const WIDTH: usize = 4;
        const COUNT: usize = 12;
        for seed in 0..60 {
            let mut number = numbers(seed);
            let mut grid = Grid::new(WIDTH, COUNT / WIDTH);
            let terminals: Vec<_> = (0..COUNT).map(|_| number(21) - 10.0).collect();
            let mut edges = Vec::new();
            for (index, terminal) in terminals.iter().enumerate() {
                grid.set_terminal(index, *terminal);
                for direction in (0..8).step_by(2) {
                    if let Some(other) = grid.neighbor(index, direction) {
                        let cost = number(7);
                        grid.connect(index, direction, cost);
                        edges.push((index, other, cost));
                    }
                }
            }
            let cost_of = |is_source: &dyn Fn(usize) -> bool| -> f32 {
                let wrong = terminals.iter().enumerate();
                let wrong = wrong.filter(|(i, terminal)| (**terminal > 0.0) != is_source(*i));
                let cut = edges
                    .iter()
                    .filter(|(a, b, _)| is_source(*a) != is_source(*b));
                wrong.map(|(_, terminal)| terminal.abs()).sum::<f32>()
                    + cut.map(|(_, _, cost)| cost).sum::<f32>()
            };
            let cheapest = (0..1_u32 << COUNT)
                .map(|bits| cost_of(&|index| bits >> index & 1 == 1))
                .fold(f32::MAX, f32::min);
            let result = grid.cut();
            assert_eq!(cost_of(&|index| result[index]), cheapest, "seed {seed}");
        }
    }
}
