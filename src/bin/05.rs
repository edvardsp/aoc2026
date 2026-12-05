use std::collections::VecDeque;

advent_of_code::solution!(5);

#[derive(Copy, Clone, Debug)]
enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl Button {
    fn press(&self, num: u64) -> u64 {
        let new = match *self {
            Button::Append(val) => num * 10 + val,
            Button::Mul(val) => num * val,
            Button::Div(val) => num / val,
            Button::Replace(from, to) => Button::replace(num, from, to),
            Button::Octal => Button::octal(num),
            Button::Backspace => num / 10,
        };
        if new > 9999 { num } else { new }
    }

    fn replace(value: u64, from: u64, to: u64) -> u64 {
        if value == 0 && from == 0 {
            return to;
        }
        let mut old = value;
        let mut new = 0;
        let mut mul = 1;
        while old != 0 {
            let mut rem = old % 10;
            if rem == from {
                rem = to;
            }
            old /= 10;
            new += rem * mul;
            mul *= 10;
        }
        new
    }

    fn octal(value: u64) -> u64 {
        let mut dec = value;
        let mut oct = 0;
        let mut mul = 1;
        while dec != 0 {
            let div = dec / 8;
            let rem = dec % 8;
            oct += rem * mul;
            mul *= 10;
            dec = div;
        }
        oct
    }
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        match &value[1..value.len() - 1] {
            "oct" => Button::Octal,
            "bksp" => Button::Backspace,
            btn if btn.starts_with('*') => Button::Mul(btn[1..].parse().expect("Invalid number")),
            btn if btn.starts_with('/') => Button::Div(btn[1..].parse().expect("Invalid number")),
            btn if let Some((lhs, rhs)) = btn.split_once("->") => Button::Replace(
                lhs.parse().expect("Invalid number"),
                rhs.parse().expect("Invalid number"),
            ),
            btn => Button::Append(btn.parse().expect("Invalid number")),
        }
    }
}

fn parse(input: &str) -> Vec<Button> {
    input.split(" ").map(Button::from).collect()
}

fn sum_reachable(buttons: &[Button], max_depth: Option<usize>) -> u64 {
    let mut visited = vec![false; 10000];
    let mut queue: VecDeque<_> = VecDeque::from([(0, 0)]);

    while let Some((value, depth)) = queue.pop_front() {
        visited[value as usize] = true;
        if max_depth.map(|max| depth < max).unwrap_or(true) {
            for button in buttons {
                let new = button.press(value);
                if !visited[new as usize] {
                    queue.push_back((new, depth + 1));
                }
            }
        }
    }

    visited
        .into_iter()
        .enumerate()
        .filter_map(|(value, visited)| if visited { Some(value as u64) } else { None })
        .sum()
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = parse(input);
    Some(sum_reachable(&buttons, Some(3)))
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons = parse(input);
    Some(sum_reachable(&buttons, None))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
