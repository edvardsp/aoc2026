use std::collections::HashMap;

advent_of_code::solution!(6);

struct Map {
    nodes: HashMap<u32, Vec<u32>>,
}

impl Map {
    fn border(&self, corner: u32, next: u32) -> Vec<u32> {
        let mut preb = corner;
        let mut curr = next;
        let mut bord = vec![preb];
        'outer: loop {
            bord.push(curr);
            if self.neighbors(curr).len() == 2 {
                break;
            }

            for &n in self.neighbors(curr) {
                if n == preb {
                    continue;
                }
                if self.neighbors(n).len() < 4 {
                    preb = curr;
                    curr = n;
                    continue 'outer;
                }
            }
        }
        bord
    }

    fn neighbors(&self, node: u32) -> &[u32] {
        &self.nodes[&node]
    }

    fn corners(&self) -> impl Iterator<Item = u32> {
        self.nodes.iter().filter_map(|(node, neighbors)| {
            if neighbors.len() == 2 {
                Some(*node)
            } else {
                None
            }
        })
    }

    fn coordinates(&self, border: &[u32]) -> HashMap<u32, (i32, i32)> {
        let mut coordinates = HashMap::new();

        let mut row = border.to_vec();
        for y in 0..border.len() {
            for (x, node) in row.iter().enumerate() {
                coordinates.insert(*node, (x as i32, y as i32));
            }
            let mut next_row = Vec::new();
            for node in &row {
                for neighbor in self.neighbors(*node) {
                    if !coordinates.contains_key(neighbor) {
                        next_row.push(*neighbor);
                        break;
                    }
                }
            }
            row = next_row;
        }

        coordinates
    }
}

impl From<&str> for Map {
    fn from(value: &str) -> Self {
        let mut nodes: HashMap<u32, Vec<u32>> = HashMap::new();
        for line in value.lines() {
            let (node, neighbors) = line.split_once('-').unwrap();
            let node = node.parse().unwrap();
            for neighbor in neighbors.split(',') {
                let neighbor: u32 = neighbor.parse().unwrap();
                nodes.entry(node).or_default().push(neighbor);
                nodes.entry(neighbor).or_default().push(node);
            }
        }
        Self { nodes }
    }
}

pub fn part_one(input: &str) -> Option<u32> {
    let map = Map::from(input);
    let corner = map.corners().nth(0).unwrap();
    let next = map.neighbors(corner)[0];
    let border = map.border(corner, next);
    let coordinates = map.coordinates(&border);
    let mid = (border.len() / 2) as _;
    let center = (mid, mid);
    coordinates
        .iter()
        .find_map(|(node, coord)| if *coord == center { Some(*node) } else { None })
}

fn extrapolate(
    coordinates: &HashMap<u32, (i32, i32)>,
    coord1: (i32, i32),
    coord2: (i32, i32),
    coord3: (i32, i32),
    at_node: u32,
) -> Option<(i32, i32)> {
    let c1 = coordinates[&1];
    let c2 = coordinates[&2];
    let c3 = coordinates[&3];
    let cg = coordinates[&at_node];

    let c1d = (c1.0 - coord1.0, c1.1 - coord1.1);
    let c2d = (c2.0 - coord2.0, c2.1 - coord2.1);
    let c3d = (c3.0 - coord3.0, c3.1 - coord3.1);
    if c1d != c2d || c1d != c3d || c2d != c3d {
        return None;
    }

    let goal = (cg.0 - c1d.0, cg.1 - c1d.1);
    Some(goal)
}

pub fn part_two(input: &str) -> Option<String> {
    part_two_solve(input, (47, 30), (29, 59), (56, 35), 2026)
}

fn part_two_solve(
    input: &str,
    coord1: (i32, i32),
    coord2: (i32, i32),
    coord3: (i32, i32),
    at_node: u32,
) -> Option<String> {
    let map = Map::from(input);

    map.corners()
        .flat_map(|corner| {
            map.neighbors(corner)
                .iter()
                .copied()
                .map(move |neighbor| (corner, neighbor))
        })
        .map(|(corner, neighbor)| map.border(corner, neighbor))
        .map(|border| map.coordinates(&border))
        .find_map(|coordinates| extrapolate(&coordinates, coord1, coord2, coord3, at_node))
        .map(|coord| format!("{},{}", coord.0, coord.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two_solve(
            &advent_of_code::template::read_file("examples", DAY),
            (11, 20),
            (10, 22),
            (12, 20),
            7,
        );
        assert_eq!(result.as_deref(), Some("12,22"));
    }
}
