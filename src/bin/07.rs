use z3::{SatResult, Solver, ast::Real};

advent_of_code::solution!(7);

type Coord = (i64, i64);

#[derive(Clone, Debug)]
enum Position<'i> {
    At(Coord),
    From(Coord, &'i str),
    Between(&'i str, &'i str),
}

impl<'i> From<&'i str> for Position<'i> {
    fn from(value: &'i str) -> Self {
        let tokens: Vec<_> = value.split(' ').collect();
        if tokens[0] == "at" {
            let (x, y) = tokens[1].split_once(',').unwrap();
            let coord = (x.parse().unwrap(), y.parse().unwrap());
            Self::At(coord)
        } else if tokens[1] == "from" {
            let (x, y) = tokens[0].split_once(',').unwrap();
            let coord = (x.parse().unwrap(), y.parse().unwrap());
            let from = tokens[2];
            Self::From(coord, from)
        } else if tokens[0] == "between" {
            let lhs = tokens[1];
            let rhs = tokens[3];
            Self::Between(lhs, rhs)
        } else {
            unreachable!("Invalid Position string")
        }
    }
}

fn parse<'i>(input: &'i str) -> Vec<(&'i str, Position<'i>)> {
    let mut instructions = Vec::new();
    for line in input.lines() {
        let tokens: Vec<_> = line.splitn(3, ' ').collect();
        let location = tokens[0];
        let position = Position::from(tokens[2]);
        instructions.push((location, position))
    }
    instructions
}

fn resolve<'i>(instructions: &[(&'i str, Position<'i>)], at: &str) -> Option<Coord> {
    let solver = Solver::new();

    fn var(name: &str) -> (Real, Real) {
        (
            Real::new_const(format!("{name}_x")),
            Real::new_const(format!("{name}_y")),
        )
    }

    fn r(v: i64) -> Real {
        Real::from_rational(v, 1)
    }

    for (loc, pos) in instructions.iter() {
        let (loc_x, loc_y) = var(loc);
        match pos {
            Position::At((x, y)) => {
                solver.assert(loc_x.eq(r(*x)));
                solver.assert(loc_y.eq(r(*y)));
            }
            Position::From((x, y), from) => {
                let (from_x, from_y) = var(from);
                solver.assert(loc_x.eq(from_x + r(*x)));
                solver.assert(loc_y.eq(from_y + r(*y)));
            }
            Position::Between(lhs, rhs) => {
                let (lhs_x, lhs_y) = var(lhs);
                let (rhs_x, rhs_y) = var(rhs);
                solver.assert((loc_x * r(2)).eq(lhs_x + rhs_x));
                solver.assert((loc_y * r(2)).eq(lhs_y + rhs_y));
            }
        }
    }

    if solver.check() != SatResult::Sat {
        panic!("No solution found");
    }

    let at_x = Real::new_const(format!("{at}_x"));
    let at_y = Real::new_const(format!("{at}_y"));

    let model = solver.get_model().unwrap();
    let (nx, dx) = model.eval(&at_x, true)?.as_rational()?;
    let (ny, dy) = model.eval(&at_y, true)?.as_rational()?;
    if dx != 1 || dy != 1 {
        panic!("Fractional result")
    }

    Some((nx, ny))
}

pub fn part_one(input: &str) -> Option<String> {
    let instructions = parse(input);
    let (x, y) = resolve(&instructions, "SHOVEL")?;
    Some(format!("{x},{y}"))
}

pub fn part_two(input: &str) -> Option<String> {
    let instructions = parse(input);
    let (x, y) = resolve(&instructions, "X")?;
    Some(format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result.as_deref(), Some("10185,13797"));
    }
}
