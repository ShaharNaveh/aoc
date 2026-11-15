use std::ops::{Deref, Index, IndexMut};

use util::{Day, aoc_main};

#[derive(Clone, Copy, Debug)]
struct Register(char);

impl From<&str> for Register {
    fn from(value: &str) -> Self {
        debug_assert_eq!(value.len(), 1);

        Self(value.chars().next().unwrap())
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Registers([isize; 2]);

impl Index<&Register> for Registers {
    type Output = isize;

    fn index(&self, index: &Register) -> &Self::Output {
        let idx = match index.0 {
            'a' => 0,
            'b' => 1,
            _ => unreachable!(),
        };

        &self.0[idx]
    }
}

impl IndexMut<&Register> for Registers {
    fn index_mut(&mut self, index: &Register) -> &mut Self::Output {
        let idx = match index.0 {
            'a' => 0,
            'b' => 1,
            _ => unreachable!(),
        };

        &mut self.0[idx]
    }
}

#[derive(Clone, Copy, Debug)]
enum Instruction {
    Hlf(Register),
    Tpl(Register),
    Inc(Register),
    Jmp(isize),
    Jie { r: Register, offset: isize },
    Jio { r: Register, offset: isize },
}

impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        let parts = value
            .trim()
            .split_ascii_whitespace()
            .map(|s| s.trim_end_matches(','))
            .collect::<Vec<_>>();

        match parts[0] {
            "hlf" => Self::Hlf(parts[1].into()),
            "tpl" => Self::Tpl(parts[1].into()),
            "inc" => Self::Inc(parts[1].into()),
            "jmp" => Self::Jmp(parts[1].parse().unwrap()),
            "jie" => Self::Jie {
                r: parts[1].into(),
                offset: parts[2].parse().unwrap(),
            },
            "jio" => Self::Jio {
                r: parts[1].into(),
                offset: parts[2].parse().unwrap(),
            },
            other => panic!("unknown instruction: '{other}'"),
        }
    }
}

#[derive(Debug)]
struct Instructions(Box<[Instruction]>);

impl Instructions {
    fn run(&self, mut registers: Registers) -> isize {
        let mut ip = 0isize;

        while let Some(ins) = usize::try_from(ip).ok().and_then(|index| self.get(index)) {
            match ins {
                Instruction::Hlf(r) => registers[r] /= 2,
                Instruction::Tpl(r) => registers[r] *= 3,
                Instruction::Inc(r) => registers[r] += 1,
                Instruction::Jmp(offset) => {
                    ip += offset;
                    continue;
                }
                Instruction::Jie { r, offset } => {
                    if registers[r] % 2 == 0 {
                        ip += offset;
                        continue;
                    }
                }
                Instruction::Jio { r, offset } => {
                    if registers[r] == 1 {
                        ip += offset;
                        continue;
                    }
                }
            }

            ip += 1;
        }

        registers[&Register('b')]
    }
}

impl From<&str> for Instructions {
    fn from(value: &str) -> Self {
        Self(value.trim().lines().map(Into::into).collect())
    }
}

impl Deref for Instructions {
    type Target = Box<[Instruction]>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

struct Day23;

impl Day for Day23 {
    type Parsed = Instructions;

    fn parse(input: &str) -> Self::Parsed {
        input.into()
    }

    fn part1(input: &Self::Parsed) -> isize {
        input.run(Registers::default())
    }

    fn part2(input: &Self::Parsed) -> isize {
        let mut registers = Registers::default();
        registers[&Register('a')] = 1;

        input.run(registers)
    }
}

aoc_main!(Day23);
