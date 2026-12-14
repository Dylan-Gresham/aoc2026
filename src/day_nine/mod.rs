use std::fs;

const INPUT: &str = "inputs/day_nine.txt";

const UP: u8 = 1 << 0;
const DOWN: u8 = 1 << 1;
const LEFT: u8 = 1 << 2;
const RIGHT: u8 = 1 << 3;

const ALL_PIPES: [(u8, u8); 6] = [
    (b'|', UP | DOWN),
    (b'-', LEFT | RIGHT),
    (b'F', DOWN | RIGHT),
    (b'7', DOWN | LEFT),
    (b'L', UP | RIGHT),
    (b'J', UP | LEFT),
];

fn pipe_mask(ch: u8) -> Option<u8> {
    match ch {
        b'|' => Some(UP | DOWN),
        b'-' => Some(LEFT | RIGHT),
        b'F' => Some(DOWN | RIGHT),
        b'7' => Some(DOWN | LEFT),
        b'L' => Some(UP | RIGHT),
        b'J' => Some(UP | LEFT),
        _ => None,
    }
}

fn base_print_time(ch: u8) -> Option<u64> {
    match ch {
        b'|' => Some(2),
        b'-' => Some(3),
        b'F' => Some(5),
        b'7' => Some(7),
        b'L' => Some(11),
        b'J' => Some(13),
        _ => None,
    }
}

fn valid_candidates(grid: &[Vec<u8>], r: usize, c: usize) -> Vec<u8> {
    let rows = grid.len();
    let cols = grid[0].len();

    let mut required = 0u8;
    let mut forbidden = 0u8;

    let neighbors: [(u8, u8, Option<(usize, usize)>); 4] = [
        (UP, DOWN, r.checked_sub(1).map(|nr| (nr, c))),
        (DOWN, UP, (r + 1 < rows).then_some((r + 1, c))),
        (LEFT, RIGHT, c.checked_sub(1).map(|nc| (r, nc))),
        (RIGHT, LEFT, (c + 1 < cols).then_some((r, c + 1))),
    ];

    for (dir, opp_dir, pos) in neighbors {
        match pos {
            None => forbidden |= dir,
            Some((nr, nc)) => {
                let neighbor = grid[nr][nc];
                if neighbor == b'#' {
                    forbidden |= dir;
                } else if let Some(n_mask) = pipe_mask(neighbor) {
                    if (n_mask & opp_dir) != 0 {
                        required |= dir;
                    } else {
                        forbidden |= dir;
                    }
                }
            }
        }
    }

    ALL_PIPES
        .iter()
        .filter_map(|&(ch, mask)| {
            ((mask & required) == required && (mask & forbidden) == 0).then_some(ch)
        })
        .collect()
}

fn deduce_traces(grid: &mut [Vec<u8>]) -> bool {
    let rows = grid.len();
    let cols = grid.first().map_or(0, Vec::len);

    loop {
        let mut changed = false;

        for r in 0..rows {
            for c in 0..cols {
                let cell = grid[r][c];
                if cell == b'#' {
                    continue;
                }

                let cands = valid_candidates(grid, r, c);
                if cell == b'.' {
                    if cands.is_empty() {
                        return false;
                    }

                    if cands.len() == 1 {
                        grid[r][c] = cands[0];
                        changed = true;
                    }
                } else if !cands.contains(&cell) {
                    return false;
                }
            }
        }

        if !changed {
            break;
        }
    }

    true
}

fn check_loop_state(grid: &[Vec<u8>], total_traces: usize) -> Result<bool, ()> {
    let rows = grid.len();
    let cols = grid[0].len();
    let n = rows * cols;

    let mut parent: Vec<usize> = (0..n).collect();
    let mut size: Vec<usize> = vec![1; n];

    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }

        x
    }

    let mut has_undecided = false;
    let mut closed_loops = 0usize;
    let mut largest_loop = 0usize;

    for r in 0..rows {
        for c in 0..cols {
            let cell = grid[r][c];
            if cell == b'#' {
                continue;
            }

            if cell == b'.' {
                has_undecided = true;
                continue;
            }

            let mask = pipe_mask(cell).unwrap();
            let u = r * cols + c;

            if (mask & RIGHT) != 0 && c + 1 < cols && pipe_mask(grid[r][c + 1]).is_some() {
                let v = r * cols + (c + 1);
                let ru = find(&mut parent, u);
                let rv = find(&mut parent, v);

                if ru == rv {
                    closed_loops += 1;
                    largest_loop = largest_loop.max(size[ru]);
                } else {
                    parent[rv] = ru;
                    size[ru] += size[rv];
                }
            }

            if (mask & DOWN) != 0 && r + 1 < rows && pipe_mask(grid[r + 1][c]).is_some() {
                let v = (r + 1) * cols + c;
                let ru = find(&mut parent, u);
                let rv = find(&mut parent, v);

                if ru == rv {
                    closed_loops += 1;
                    largest_loop = largest_loop.max(size[ru]);
                } else {
                    parent[rv] = ru;
                    size[ru] += size[rv];
                }
            }
        }
    }

    if closed_loops > 1 {
        return Err(());
    }

    if closed_loops == 1 && largest_loop < total_traces {
        return Err(());
    }

    Ok(!has_undecided && closed_loops == 1 && largest_loop == total_traces)
}

fn solve_single_loop(grid: &mut Vec<Vec<u8>>, total_traces: usize) -> bool {
    if !deduce_traces(grid) {
        return false;
    }

    match check_loop_state(grid, total_traces) {
        Err(()) => return false,
        Ok(true) => return true,
        Ok(false) => {}
    }

    let mut best_cell: Option<(usize, usize, Vec<u8>)> = None;
    for r in 0..grid.len() {
        for c in 0..grid[0].len() {
            if grid[r][c] == b'.' {
                let cands = valid_candidates(grid, r, c);
                if cands.is_empty() {
                    return false;
                }

                let replace = match &best_cell {
                    None => true,
                    Some((_, _, best_cands)) => cands.len() < best_cands.len(),
                };

                if replace {
                    best_cell = Some((r, c, cands));

                    if best_cell.as_ref().unwrap().2.len() == 2 {
                        break;
                    }
                }
            }
        }

        if matches!(&best_cell, Some((_, _, cands)) if cands.len() == 2) {
            break;
        }
    }

    let Some((r, c, cands)) = best_cell else {
        return false;
    };

    for ch in cands {
        let mut next_grid = grid.clone();
        next_grid[r][c] = ch;

        if solve_single_loop(&mut next_grid, total_traces) {
            *grid = next_grid;
            return true;
        }
    }

    false
}

fn total_print_time(grid: &[Vec<u8>]) -> u64 {
    let mut total = 0u64;

    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            if let Some(base) = base_print_time(ch) {
                let factor = 1 + (r as u64) + 1000 * (c as u64);
                total += base * factor;
            }
        }
    }

    total
}

fn part_one(initial_grid: &[Vec<u8>]) -> u64 {
    let mut grid = initial_grid.to_vec();
    let ok = deduce_traces(&mut grid);
    assert!(ok, "Part 1 constraint propagation hit a contradiction");

    total_print_time(&grid)
}

fn part_two(initial_grid: &[Vec<u8>]) -> u64 {
    let mut grid = initial_grid.to_vec();
    let total_traces = grid.iter().flatten().filter(|&&ch| ch != b'#').count();

    let solved = solve_single_loop(&mut grid, total_traces);
    assert!(solved, "No single closed loop solution found for Part 2");

    total_print_time(&grid)
}

pub fn solve() {
    let content = fs::read_to_string(INPUT).expect("Failed to read input file");
    let grid: Vec<Vec<u8>> = content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.as_bytes().to_vec())
        .collect();

    println!("Part 1 print time: {}", part_one(&grid));
    println!("Part 2 print time: {}", part_two(&grid));
}
