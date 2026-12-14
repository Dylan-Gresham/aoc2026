use std::fs;

const INPUT: &str = "inputs/day_eleven.txt";
const TARGET: i128 = 2026;
const NEG_INF: i128 = i128::MIN / 4;
const POS_INF: i128 = i128::MAX / 4;

#[derive(Clone, Copy, Debug)]
enum Op {
    Add(i128),
    SubFrom(i128),
}

#[derive(Clone, Copy, Debug)]
enum Cond {
    LessThan(i128),
    GreaterThan(i128),
}

impl Cond {
    fn holds(self, acc: i128) -> bool {
        match self {
            Self::LessThan(y) => acc < y,
            Self::GreaterThan(y) => acc > y,
        }
    }

    fn split_domains(self) -> (Interval, Interval) {
        match self {
            Self::LessThan(y) => (Interval::new(NEG_INF, y - 1), Interval::new(y, POS_INF)),
            Self::GreaterThan(y) => (Interval::new(y + 1, POS_INF), Interval::new(NEG_INF, y)),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Instruction {
    op: Op,
    cond: Option<Cond>,
}

impl Instruction {
    fn execute(self, acc: i128) -> i128 {
        if let Some(c) = self.cond {
            if !c.holds(acc) {
                return acc;
            }
        }

        match self.op {
            Op::Add(x) => acc + x,
            Op::SubFrom(x) => x - acc,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Interval {
    lo: i128,
    hi: i128,
}

impl Interval {
    fn new(lo: i128, hi: i128) -> Self {
        Self { lo, hi }
    }

    fn intersect(self, other: Self) -> Option<Self> {
        let lo = self.lo.max(other.lo);
        let hi = self.hi.min(other.hi);

        (lo <= hi).then_some(Self { lo, hi })
    }

    fn preimage(self, op: Op) -> Self {
        match op {
            Op::Add(x) => Self::new(self.lo - x, self.hi - x),
            Op::SubFrom(x) => Self::new(x - self.hi, x - self.lo),
        }
    }

    fn len(self) -> i128 {
        assert!(
            self.lo > NEG_INF / 2 && self.hi < POS_INF / 2,
            "Solution set contains unbounded interval: {:?}",
            self
        );

        self.hi - self.lo + 1
    }
}

fn normalize_intervals(mut intervals: Vec<Interval>) -> Vec<Interval> {
    if intervals.is_empty() {
        return intervals;
    }

    intervals.sort_unstable();
    let mut merged = Vec::with_capacity(intervals.len());
    let mut current = intervals[0];

    for next in intervals.into_iter().skip(1) {
        if next.lo <= current.hi + 1 {
            current.hi = current.hi.max(next.hi);
        } else {
            merged.push(current);
            current = next;
        }
    }

    merged.push(current);

    merged
}

fn invert_step(after: &[Interval], instr: Instruction) -> Vec<Interval> {
    let mut before = Vec::new();

    match instr.cond {
        None => {
            for &iv in after {
                before.push(iv.preimage(instr.op));
            }
        }
        Some(cond) => {
            let (true_dom, false_dom) = cond.split_domains();
            for &iv in after {
                if let Some(valid_true) = iv.preimage(instr.op).intersect(true_dom) {
                    before.push(valid_true);
                }

                if let Some(valid_false) = iv.intersect(false_dom) {
                    before.push(valid_false);
                }
            }
        }
    }

    normalize_intervals(before)
}

fn parse_program(input: &str) -> Vec<Instruction> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (op_part, cond) = match line.split_once(" if ") {
                Some((lhs, rhs)) => {
                    let cond_str = rhs
                        .trim()
                        .strip_prefix("acc ")
                        .unwrap_or_else(|| panic!("Malformed condition: '{line}'"));

                    let parsed_cond = if let Some(val) = cond_str.strip_prefix("< ") {
                        Cond::LessThan(val.trim().parse().expect("Invalid < threshold"))
                    } else if let Some(val) = cond_str.strip_prefix("> ") {
                        Cond::GreaterThan(val.trim().parse().expect("Invalid > threshold"))
                    } else {
                        panic!("Unsupported comparison operator: '{line}'");
                    };

                    (lhs.trim(), Some(parsed_cond))
                }
                None => (line, None),
            };

            let expr = op_part
                .strip_prefix("acc = ")
                .unwrap_or_else(|| panic!("Malformed assignment: '{line}'"));

            let op = if let Some(val) = expr.strip_prefix("acc + ") {
                Op::Add(val.trim().parse().expect("Invalid Add operand"))
            } else if let Some(val) = expr.strip_suffix(" - acc") {
                Op::SubFrom(val.trim().parse().expect("Invalid SubFrom operand"))
            } else {
                panic!("Unsupported operation: '{line}'");
            };

            Instruction { op, cond }
        })
        .collect()
}

fn run_program(program: &[Instruction], initial_acc: i128) -> i128 {
    program
        .iter()
        .fold(initial_acc, |acc, instr| instr.execute(acc))
}

fn part_one(program: &[Instruction]) -> i128 {
    run_program(program, TARGET)
}

fn part_two(program: &[Instruction]) -> i128 {
    let mut valid = vec![Interval::new(TARGET, TARGET)];

    for &instr in program.iter().rev() {
        valid = invert_step(&valid, instr);
    }

    valid.iter().map(|iv| iv.len()).sum()
}

pub fn solve() {
    let content = fs::read_to_string(INPUT).expect("Failed to read input file");
    let program = parse_program(&content);

    println!("Part 1 location ID: {}", part_one(&program));
    println!("Part 2 valid location ID count: {}", part_two(&program));
}
