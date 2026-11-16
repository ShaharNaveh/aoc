use util::{Day, IVec2, aoc_main};

fn code_at(target: IVec2) -> usize {
    let mut pos = IVec2::ONE;
    let mut value = 20151125;

    loop {
        if pos == target {
            return value;
        }
        value = (value * 252533) % 33554393;

        pos += IVec2::new(1, -1);
        if pos.y <= 0 {
            pos = pos.with_y(pos.x).with_x(1);
        }
    }
}

struct Day25;

impl Day for Day25 {
    type Parsed = IVec2;

    fn parse(input: &str) -> Self::Parsed {
        let nums = input
            .trim()
            .split_ascii_whitespace()
            .filter_map(|s| s.trim_end_matches(|c| matches!(c, ',' | '.')).parse().ok())
            .collect::<Vec<_>>();
        IVec2::new(nums[1], nums[0])
    }

    fn part1(input: &Self::Parsed) -> usize {
        code_at(*input)
    }
}

aoc_main!(Day25);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        for (pos, expected) in [
            (IVec2::new(1, 1), 20151125),
            (IVec2::new(1, 2), 31916031),
            (IVec2::new(2, 1), 18749137),
            (IVec2::new(1, 3), 16080970),
        ] {
            assert_eq!(code_at(pos), expected, "{pos:?}");
        }
    }
}
