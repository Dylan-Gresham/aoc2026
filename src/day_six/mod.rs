use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

const INPUT: &str = "inputs/day_six.txt";
const GRID_OUTPUT: &str = "outputs/day_six_grid.txt";

type Graph = HashMap<usize, Vec<usize>>;

fn parse_graph(input: &str) -> Graph {
    let mut adj_sets: HashMap<usize, HashSet<usize>> = HashMap::new();

    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (lhs, rhs) = line
            .split_once('-')
            .unwrap_or_else(|| panic!("Malformed line: {line}"));

        let u: usize = lhs
            .trim()
            .parse()
            .unwrap_or_else(|e| panic!("Invalid node ID '{lhs}': {e}"));

        adj_sets.entry(u).or_default();

        for part in rhs.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let v: usize = part
                .parse()
                .unwrap_or_else(|e| panic!("Invalid neighbor ID '{part}': {e}"));

            adj_sets.entry(u).or_default().insert(v);
            adj_sets.entry(v).or_default().insert(u);
        }
    }

    adj_sets
        .into_iter()
        .map(|(k, v)| {
            let mut neighbors: Vec<usize> = v.into_iter().collect();
            neighbors.sort_unstable();
            (k, neighbors)
        })
        .collect()
}

fn reconstruct_grid(graph: &Graph) -> Vec<Vec<usize>> {
    let total = graph.len();
    let n = (total as f64).sqrt().round() as usize;
    assert_eq!(n * n, total, "Node count {total} is not a perfect square");

    if n == 1 {
        let &only = graph.keys().next().expect("Graph is empty");
        return vec![vec![only]];
    }

    let mut grid = vec![vec![0usize; n]; n];
    let mut placed: HashSet<usize> = HashSet::with_capacity(total);

    let (&start_corner, start_neighbors) = graph
        .iter()
        .find(|(_, nbrs)| nbrs.len() == 2)
        .expect("No corner node (degree 2) found");

    grid[0][0] = start_corner;
    placed.insert(start_corner);

    let mut prev = start_corner;
    let mut curr = start_neighbors[0];
    grid[0][1] = curr;
    placed.insert(curr);

    for c in 2..n {
        let next = *graph[&curr]
            .iter()
            .find(|&&nbr| nbr != prev && !placed.contains(&nbr) && graph[&nbr].len() <= 3)
            .unwrap_or_else(|| panic!("Failed to trace top edge at col {c} from node {curr}"));

        grid[0][c] = next;
        placed.insert(next);
        prev = curr;
        curr = next;
    }

    for r in 1..n {
        for c in 0..n {
            let above = grid[r - 1][c];
            let below = *graph[&above]
                .iter()
                .find(|&&nbr| !placed.contains(&nbr))
                .unwrap_or_else(|| {
                    panic!("Failed to find downward neighbor for node {above} at ({r}, {c})")
                });

            grid[r][c] = below;
            placed.insert(below);
        }
    }

    grid
}

fn save_grid_to_file(grid: &[Vec<usize>], path: &str) {
    let n = grid.len();
    let width = grid
        .iter()
        .flatten()
        .map(|id| id.to_string().len())
        .max()
        .unwrap_or(1);

    let mut out = String::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &id) in row.iter().enumerate() {
            if c > 0 {
                out.push_str("--");
            }
            let _ = write!(out, "{id:>width$}");
        }
        out.push('\n');

        if r + 1 < n {
            for c in 0..n {
                if c > 0 {
                    out.push_str("  ");
                }
                let _ = write!(out, "{:>width$}", "|");
            }
            out.push('\n');
        }
    }

    if let Some(parent) = Path::new(path).parent() {
        fs::create_dir_all(parent).expect("Failed to create output directory");
    }
    fs::write(path, out).expect("Failed to write grid file");
}

fn find_light_rc(grid: &[Vec<usize>], target_id: usize) -> (isize, isize) {
    for (r, row) in grid.iter().enumerate() {
        for (c, &id) in row.iter().enumerate() {
            if id == target_id {
                return (r as isize, c as isize);
            }
        }
    }
    panic!("Light ID {target_id} not found in grid");
}

pub fn part_one(grid: &[Vec<usize>]) -> usize {
    let mid = grid.len() / 2;
    grid[mid][mid]
}

pub fn part_two(grid: &[Vec<usize>]) -> String {
    let (r1, c1) = find_light_rc(grid, 1);
    let (r2, c2) = find_light_rc(grid, 2);
    let (r3, c3) = find_light_rc(grid, 3);
    let (rt, ct) = find_light_rc(grid, 2026);

    let (x1, y1): (isize, isize) = (47, 30);
    let (x2, y2): (isize, isize) = (29, 59);
    let (x3, y3): (isize, isize) = (56, 35);

    let dr2 = r2 - r1;
    let dc2 = c2 - c1;
    let dr3 = r3 - r1;
    let dc3 = c3 - c1;

    let det = dr2 * dc3 - dc2 * dr3;
    assert_ne!(
        det, 0,
        "Anchor lights 1, 2, and 3 are collinear in grid space"
    );

    let dx2 = x2 - x1;
    let dx3 = x3 - x1;
    let dy2 = y2 - y1;
    let dy3 = y3 - y1;

    let ax_num = dx2 * dc3 - dc2 * dx3;
    let bx_num = dr2 * dx3 - dx2 * dr3;
    let ay_num = dy2 * dc3 - dc2 * dy3;
    let by_num = dr2 * dy3 - dy2 * dr3;

    assert_eq!(ax_num % det, 0, "Non-integer affine x coefficient");
    assert_eq!(bx_num % det, 0, "Non-integer affine x coefficient");
    assert_eq!(ay_num % det, 0, "Non-integer affine y coefficient");
    assert_eq!(by_num % det, 0, "Non-integer affine y coefficient");

    let ax = ax_num / det;
    let bx = bx_num / det;
    let ay = ay_num / det;
    let by = by_num / det;

    let tx = x1 - ax * r1 - bx * c1;
    let ty = y1 - ay * r1 - by * c1;

    let xt = ax * rt + bx * ct + tx;
    let yt = ay * rt + by * ct + ty;

    format!("{xt},{yt}")
}

pub fn solve() {
    let content = fs::read_to_string(INPUT).expect("Failed to read input file");
    let graph = parse_graph(&content);
    let grid = reconstruct_grid(&graph);

    save_grid_to_file(&grid, GRID_OUTPUT);
    println!(
        "Saved reconstructed grid ({}x{}) to {}",
        grid.len(),
        grid.len(),
        GRID_OUTPUT
    );
    println!("Part 1 middle light ID: {}", part_one(&grid));
    println!("Part 2 coordinates of light 2026: {}", part_two(&grid));
}
