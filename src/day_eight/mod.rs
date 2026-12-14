use std::fs;

const INPUT: &str = "inputs/day_eight.txt";
const PART_TWO_OFFSET: u128 = 100_000_000_000_000;

#[derive(Clone, Debug)]
struct Config {
    seed: String,
    start: u128,
    length: usize,
}

fn parse_input(input: &str) -> Config {
    let mut seed = None;
    let mut start = None;
    let mut length = None;

    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(val) = line.strip_prefix("Seed:") {
            seed = Some(val.trim().to_string());
        } else if let Some(val) = line.strip_prefix("Password start:") {
            start = Some(val.trim().parse::<u128>().expect("Invalid Password start"));
        } else if let Some(val) = line.strip_prefix("Password length:") {
            length = Some(
                val.trim()
                    .parse::<usize>()
                    .expect("Invalid Password length"),
            );
        }
    }

    Config {
        seed: seed.expect("Missing Seed"),
        start: start.expect("Missing Password start"),
        length: length.expect("Missing Password length"),
    }
}

/// Finds step N >= 1 such that (N - 1) * N / 2 <= d < N * (N + 1) / 2.
fn find_step(d: u128) -> u128 {
    // Approximate N from sqrt(2 * d), then refine with exact u128 arithmetic
    let mut n = ((2.0 * (d as f64)).sqrt() as u128).max(1);
    while (n - 1) * n / 2 > d {
        n -= 1;
    }
    while n * (n + 1) / 2 <= d {
        n += 1;
    }
    n
}

fn char_at(seed: &[u8], mut idx: u128) -> u8 {
    let seed_len = seed.len() as u128;
    assert!(seed_len > 0, "Seed must not be empty");

    while idx >= seed_len {
        let d = idx - seed_len;
        let n = find_step(d);
        let prev_added = (n - 1) * n / 2;
        let offset = d - prev_added; // 0 <= offset < n
        // Reversed slice originally spanned [n - 1 ..= 2*n - 2]
        idx = 2 * n - 2 - offset;
    }

    seed[idx as usize]
}

fn extract_password(seed: &str, start_1_indexed: u128, length: usize) -> String {
    let start_0 = start_1_indexed
        .checked_sub(1)
        .expect("Password start must be >= 1");
    let seed_bytes = seed.as_bytes();

    let bytes: Vec<u8> = (0..length as u128)
        .map(|i| char_at(seed_bytes, start_0 + i))
        .collect();

    String::from_utf8(bytes).expect("Invalid UTF-8 in password")
}

fn part_one(cfg: &Config) -> String {
    extract_password(&cfg.seed, cfg.start, cfg.length)
}

fn part_two(cfg: &Config) -> String {
    extract_password(&cfg.seed, cfg.start + PART_TWO_OFFSET, cfg.length)
}

pub fn solve() {
    let content = fs::read_to_string(INPUT).expect("Failed to read input file");
    let cfg = parse_input(&content);

    println!("Part 1 password: {}", part_one(&cfg));
    println!("Part 2 password: {}", part_two(&cfg));
}
