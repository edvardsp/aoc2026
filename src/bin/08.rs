advent_of_code::solution!(8);

struct Password {
    seed: String,
    start: usize,
    len: usize,
}

impl Password {
    fn backwards(&self, index: usize) -> usize {
        let mut start = 0;
        let mut total_len = self.seed.len();
        for i in 1.. {
            if index <= total_len {
                break;
            }

            total_len += i;
            start += 1;
        }

        let offset = total_len - index;
        start + offset
    }

    fn resolve(&self, mut index: usize) -> usize {
        while index > self.seed.len() {
            index = self.backwards(index);
        }
        index
    }

    fn generate(&self) -> String {
        let chars: Vec<_> = self.seed.chars().collect();
        (self.start..self.start + self.len)
            .map(|n| self.resolve(n))
            .map(|idx| chars[idx - 1])
            .collect()
    }
}

impl From<&str> for Password {
    fn from(value: &str) -> Self {
        let lines: Vec<_> = value.lines().collect();
        let seed = lines[0][6..].parse().unwrap();
        let start = lines[1][16..].parse().unwrap();
        let len = lines[2][17..].parse().unwrap();
        Self { seed, start, len }
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let password = Password::from(input);
    Some(password.generate())
}

pub fn part_two(input: &str) -> Option<String> {
    let mut password = Password::from(input);
    password.start += 100000000000000;
    Some(password.generate())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result.as_deref(), Some("dceacbed"));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result.as_deref(), Some("edebcaac"));
    }
}
