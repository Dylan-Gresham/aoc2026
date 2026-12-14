use std::fs;

const INPUT: &str = "inputs/day_four.txt";

fn min_instructions(barcode: &[u8]) -> usize {
    let n = barcode.len();
    if n == 0 {
        return 0;
    }

    for len in 1..=n {
        let mut slot_color = vec![None::<u8>; len];
        let mut valid = true;

        for (i, &ch) in barcode.iter().enumerate() {
            if ch == b'?' {
                continue;
            }

            let slot = i % len;
            match slot_color[slot] {
                None => slot_color[slot] = Some(ch),
                Some(existing) if existing == ch => {}
                Some(_) => {
                    valid = false;
                    break;
                }
            }
        }

        if valid {
            return len;
        }
    }

    n
}

fn part_one(lines: &[&str]) -> usize {
    lines
        .iter()
        .map(|line| min_instructions(line.as_bytes()))
        .sum()
}

fn part_two(lines: &[&str]) -> usize {
    let combined: Vec<u8> = lines
        .iter()
        .flat_map(|line| line.as_bytes().iter().copied())
        .collect();

    min_instructions(&combined)
}

pub fn solve() {
    let content = fs::read_to_string(INPUT).expect("Failed to read input file");

    let lines: Vec<&str> = content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();

    println!("Total instructions: {}", part_one(&lines));
    println!("Combined instructions: {}", part_two(&lines));
}
