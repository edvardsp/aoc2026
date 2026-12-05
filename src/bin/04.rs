advent_of_code::solution!(4);

fn price(barcode: &[char]) -> usize {
    for n in 1..barcode.len() {
        if barcode
            .chunks(n)
            .try_fold(vec!['?'; n], |mut acc, chunk| {
                for (current, char) in acc.iter_mut().zip(chunk.iter()) {
                    match (*current, *char) {
                        (_, '?') => {}
                        ('?', _) => *current = *char,
                        (lhs, rhs) if lhs != rhs => return None,
                        (_, _) => {}
                    }
                }
                Some(acc)
            })
            .is_some()
        {
            return n;
        }
    }
    barcode.len()
}

pub fn part_one(input: &str) -> Option<usize> {
    let barcodes = input.lines().map(|line| line.chars().collect::<Vec<_>>());
    let summa = barcodes.map(|barcode| price(&barcode)).sum();
    Some(summa)
}

pub fn part_two(input: &str) -> Option<usize> {
    let barcode: Vec<_> = input.lines().flat_map(|line| line.chars()).collect();
    let summa = price(&barcode);
    Some(summa)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
