use std::fs;

const INPUT: &str = "inputs/day_two.txt";
const LT: [[usize; 6]; 6] = [
    [6, 1, 2, 3, 4, 5],
    [5, 6, 1, 2, 3, 4],
    [4, 5, 6, 1, 2, 3],
    [3, 4, 5, 6, 1, 2],
    [2, 3, 4, 5, 6, 1],
    [1, 2, 3, 4, 5, 6],
];

fn waypoint_index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid waypoint: {}", c),
    }
}

fn part_one(program: &str) -> usize {
    let mut current_idx = waypoint_index('r');
    let mut total_movement = 0;

    for to in program.trim().chars() {
        let next_idx = waypoint_index(to);
        total_movement += LT[current_idx][next_idx];
        current_idx = next_idx;
    }

    total_movement
}

fn part_two(program: &str) -> usize {
    let mut counts = [0usize; 6];
    let mut remaining = 0usize;

    for c in program.trim().chars() {
        counts[waypoint_index(c)] += 1;
        remaining += 1;
    }

    let mut current_idx = waypoint_index('r');
    let mut total_movement = 0;

    while remaining > 0 {
        let mut best_next = None;
        let mut best_dist = 0;

        for (next_idx, &count) in counts.iter().enumerate() {
            if count > 0 {
                let dist = LT[current_idx][next_idx];
                if best_next.is_none() || dist > best_dist {
                    best_dist = dist;
                    best_next = Some(next_idx);
                }
            }
        }

        let next_idx = best_next.expect("remaining > 0 guarantees at least one available waypoint");
        total_movement += best_dist;
        counts[next_idx] -= 1;
        remaining -= 1;
        current_idx = next_idx;
    }

    total_movement
}

pub fn solve() {
    let program = fs::read_to_string(INPUT).expect("Failed to read input file");
    println!("Part 1 total distance: {}", part_one(&program));
    println!("Part 2 total distance: {}", part_two(&program));
}
