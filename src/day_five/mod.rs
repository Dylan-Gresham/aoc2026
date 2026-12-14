use std::collections::HashSet;
use std::fs;

const INPUT: &str = "inputs/day_five.txt";
const MAX_VALUE: u64 = 9999;

#[derive(Clone, Debug)]
enum Button {
    Append(String),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn parse_token(token: &str) -> Result<Self, String> {
        let inner = token
            .trim()
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(|| format!("Malformed button token: {token}"))?
            .trim();

        if inner == "oct" {
            Ok(Self::Oct)
        } else if inner == "bksp" {
            Ok(Self::Bksp)
        } else if let Some(rest) = inner.strip_prefix('*') {
            let n = rest
                .trim()
                .parse::<u64>()
                .map_err(|e| format!("Invalid multiplier in {token}: {e}"))?;
            Ok(Self::Mul(n))
        } else if let Some(rest) = inner.strip_prefix('/') {
            let n = rest
                .trim()
                .parse::<u64>()
                .map_err(|e| format!("Invalid divisor in {token}: {e}"))?;
            Ok(Self::Div(n))
        } else if let Some((from, to)) = inner.split_once("->") {
            Ok(Self::Replace(
                from.trim().to_string(),
                to.trim().to_string(),
            ))
        } else {
            let _ = inner
                .parse::<u64>()
                .map_err(|e| format!("Invalid append value in {token}: {e}"))?;
            Ok(Self::Append(inner.to_string()))
        }
    }

    fn apply_raw(&self, val: u64) -> u64 {
        match self {
            Self::Append(a) => {
                if val == 0 {
                    a.parse::<u64>().unwrap_or(0)
                } else {
                    format!("{val}{a}").parse::<u64>().unwrap_or(u64::MAX)
                }
            }
            Self::Mul(a) => val.saturating_mul(*a),
            Self::Div(a) => {
                if *a == 0 {
                    0
                } else {
                    val / *a
                }
            }
            Self::Replace(from, to) => {
                let s = val.to_string().replace(from, to);
                if s.is_empty() {
                    0
                } else {
                    s.parse::<u64>().unwrap_or(u64::MAX)
                }
            }
            Self::Oct => format!("{val:o}").parse::<u64>().unwrap_or(u64::MAX),
            Self::Bksp => val / 10,
        }
    }

    fn apply(&self, val: u64, enforce_four_digits: bool) -> u64 {
        let next = self.apply_raw(val);
        if enforce_four_digits && next > MAX_VALUE {
            val
        } else {
            next
        }
    }
}

fn parse_buttons(input: &str) -> Vec<Button> {
    let mut buttons = Vec::new();
    let mut start = None;

    for (idx, ch) in input.char_indices() {
        match ch {
            '[' => start = Some(idx),
            ']' => {
                if let Some(s) = start.take() {
                    let token = &input[s..=idx];
                    buttons.push(Button::parse_token(token).unwrap_or_else(|err| panic!("{err}")));
                }
            }
            _ => {}
        }
    }

    buttons
}

fn bfs_reachable(buttons: &[Button], max_presses: Option<usize>, enforce_four_digits: bool) -> u64 {
    let mut reachable: HashSet<u64> = HashSet::new();
    let mut frontier: Vec<u64> = vec![0];
    reachable.insert(0);

    let mut depth = 0usize;
    while !frontier.is_empty() {
        if let Some(limit) = max_presses
            && depth >= limit
        {
            break;
        }

        let mut next_frontier = Vec::new();
        for &val in &frontier {
            for button in buttons {
                let next_val = button.apply(val, enforce_four_digits);
                if reachable.insert(next_val) {
                    next_frontier.push(next_val);
                }
            }
        }

        frontier = next_frontier;
        depth += 1;
    }

    reachable.iter().sum()
}

fn part_one(buttons: &[Button]) -> u64 {
    bfs_reachable(buttons, Some(3), false)
}

fn part_two(buttons: &[Button]) -> u64 {
    bfs_reachable(buttons, None, true)
}

pub fn solve() {
    let content = fs::read_to_string(INPUT).expect("Failed to read input file");
    let buttons = parse_buttons(&content);

    println!("Part 1 sum: {}", part_one(&buttons));
    println!("Part 2 sum: {}", part_two(&buttons));
}
