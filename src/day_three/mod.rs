use std::fs;

const INPUT: &str = "inputs/day_three.txt";

fn part_one(file_contents: String) {
    let grid: Vec<Vec<u8>> = file_contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.as_bytes().to_vec())
        .collect();

    let rows = grid.len();
    let cols = grid.first().map_or(0, Vec::len);

    let mut squares: usize = 0;

    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] != b'#' {
                continue;
            }

            let max_s = (rows - 1 - r).min(cols - 1 - c);
            for s in 1..=max_s {
                if grid[r][c + s] == b'#' && grid[r + s][c] == b'#' && grid[r + s][c + s] == b'#' {
                    squares += 1;
                }
            }
        }
    }

    println!("Total squares: {}", squares);
}

fn part_two(file_contents: String) {
    let grid: Vec<Vec<u8>> = file_contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.as_bytes().to_vec())
        .collect();

    let rows = grid.len() as isize;
    let cols = grid.first().map_or(0, Vec::len) as isize;

    let mut trees: Vec<(isize, isize)> = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == b'#' {
                trees.push((r as isize, c as isize));
            }
        }
    }

    let is_tree = |r: isize, c: isize| -> bool {
        r >= 0 && r < rows && c >= 0 && c < cols && grid[r as usize][c as usize] == b'#'
    };

    let mut oriented_edges: usize = 0;

    for &(r1, c1) in &trees {
        for &(r2, c2) in &trees {
            if r1 == r2 && c1 == c2 {
                continue;
            }

            let dr = r2 - r1;
            let dc = c2 - c1;

            let r3 = r2 - dc;
            let c3 = c2 + dr;
            let r4 = r1 - dc;
            let c4 = c1 + dr;

            if is_tree(r3, c3) && is_tree(r4, c4) {
                oriented_edges += 1;
            }
        }
    }

    let total_squares = oriented_edges / 4;
    println!("Total squares (including rotated): {}", total_squares);
}

pub fn solve() {
    let content = fs::read_to_string(INPUT).expect("Failed to read input file");

    part_one(content.clone());
    part_two(content);
}
