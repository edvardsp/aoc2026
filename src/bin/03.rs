use itertools::Itertools;
use ndarray::Array2;
use std::collections::HashSet;

advent_of_code::solution!(3);

struct Map {
    tiles: Array2<char>,
}

impl Map {
    fn new(input: &str) -> Self {
        let tiles: Vec<_> = input.lines().flat_map(|line| line.chars()).collect();
        let width = input.lines().next().expect("Empty input").len();
        let height = tiles.len() / width;
        let tiles = Array2::from_shape_vec((height, width), tiles).expect("Invalid shape");
        Self { tiles }
    }

    fn trees(&self) -> impl Iterator<Item = (usize, usize)> {
        self.tiles
            .indexed_iter()
            .filter_map(|(coord, tile)| if *tile == '#' { Some(coord) } else { None })
    }

    fn squares(&self, pred: impl Fn(&[(usize, usize); 2]) -> bool) -> usize {
        let trees: HashSet<_> = self.trees().collect();
        self.trees()
            .array_combinations()
            .filter(pred)
            .filter_map(|[corner0, corner1]| corners(corner0, corner1))
            .filter(|[corner2, corner3]| trees.contains(&corner2) && trees.contains(&corner3))
            .count()
    }
}

fn corners(corner0: (usize, usize), corner1: (usize, usize)) -> Option<[(usize, usize); 2]> {
    let (y0, x0) = corner0;
    let (y1, x1) = corner1;

    let dx = x0.abs_diff(x1);
    let dy = y0.abs_diff(y1);

    if dy > x1 {
        return None;
    }
    let y2 = y1 + dx;
    let x2 = x1 - dy;
    let corner2 = (y2, x2);

    if dy > y2 || dx > x2 {
        return None;
    }
    let y3 = y2 - dy;
    let x3 = x2 - dx;
    let corner3 = (y3, x3);

    Some([corner2, corner3])
}

pub fn part_one(input: &str) -> Option<usize> {
    let map = Map::new(input);
    // We only check corners on the same row, hence y1 == y0
    let summa = map.squares(|[(y0, x0), (y1, x1)]| y1 == y0 && x1 > x0);
    Some(summa)
}

pub fn part_two(input: &str) -> Option<usize> {
    let map = Map::new(input);
    // We map only the first quarter rotation, as x1 == x0 would overlap into the next quarter rotation
    let summa = map.squares(|[(y0, x0), (y1, x1)]| y1 >= y0 && x1 > x0);
    Some(summa)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(5));
    }
}
