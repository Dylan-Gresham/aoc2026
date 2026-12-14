use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::fs;
use std::time::Instant;

const INPUT: &str = "inputs/day_ten.txt";

type Coord = (usize, usize);
type Grid = Vec<Vec<u8>>;

#[derive(Clone, Copy, Debug)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    const ALL: [Self; 4] = [Self::Up, Self::Down, Self::Left, Self::Right];

    fn step(self, (r, c): Coord, rows: usize, cols: usize) -> Option<Coord> {
        match self {
            Self::Up => r.checked_sub(1).map(|nr| (nr, c)),
            Self::Down => (r + 1 < rows).then_some((r + 1, c)),
            Self::Left => c.checked_sub(1).map(|nc| (r, nc)),
            Self::Right => (c + 1 < cols).then_some((r, c + 1)),
        }
    }
}

fn parse_regions(input: &str) -> Vec<Grid> {
    let mut regions = Vec::new();
    let mut current: Grid = Vec::new();

    for line in input.lines() {
        let trimmed = line.trim_end_matches('\r');
        if trimmed.trim().is_empty() {
            if !current.is_empty() {
                regions.push(current);
                current = Vec::new();
            }
        } else {
            current.push(trimmed.as_bytes().to_vec());
        }
    }

    if !current.is_empty() {
        regions.push(current);
    }

    regions
}

fn bfs_distances_from(grid: &Grid, start: Coord) -> HashMap<Coord, usize> {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut dist = HashMap::new();
    let mut queue = VecDeque::new();

    dist.insert(start, 0);
    queue.push_back(start);

    while let Some((r, c)) = queue.pop_front() {
        let d = dist[&(r, c)];
        for dir in Dir::ALL {
            if let Some(next) = dir.step((r, c), rows, cols) {
                if grid[next.0][next.1] != b'#' && !dist.contains_key(&next) {
                    dist.insert(next, d + 1);
                    queue.push_back(next);
                }
            }
        }
    }

    dist
}

fn min_assignment_cost(
    robots: &[Coord],
    shelters: &[Coord],
    dist_cache: &HashMap<Coord, HashMap<Coord, usize>>,
    r_idx: usize,
    used_mask: u64,
    current_cost: usize,
    best_cost: &mut usize,
) {
    if current_cost >= *best_cost {
        return;
    }
    if r_idx == robots.len() {
        *best_cost = current_cost;
        return;
    }

    let dists = &dist_cache[&robots[r_idx]];
    for (s_idx, &shelter) in shelters.iter().enumerate() {
        if (used_mask & (1u64 << s_idx)) != 0 {
            continue;
        }
        if let Some(&d) = dists.get(&shelter) {
            min_assignment_cost(
                robots,
                shelters,
                dist_cache,
                r_idx + 1,
                used_mask | (1u64 << s_idx),
                current_cost + d,
                best_cost,
            );
        }
    }
}

fn heuristic(
    robots: &[Coord],
    shelters: &[Coord],
    grid: &Grid,
    dist_cache: &mut HashMap<Coord, HashMap<Coord, usize>>,
) -> Option<usize> {
    for &r in robots {
        dist_cache
            .entry(r)
            .or_insert_with(|| bfs_distances_from(grid, r));
    }

    let mut best = usize::MAX;
    min_assignment_cost(robots, shelters, dist_cache, 0, 0, 0, &mut best);
    (best != usize::MAX).then_some(best)
}

fn extract_entities(grid: &Grid) -> (Vec<Coord>, Vec<Coord>) {
    let mut robots = Vec::new();
    let mut shelters = Vec::new();

    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            match ch {
                b'@' => robots.push((r, c)),
                b'S' => shelters.push((r, c)),
                _ => {}
            }
        }
    }

    robots.sort_unstable();
    (robots, shelters)
}

fn min_individual_instructions(grid: &Grid) -> u128 {
    let rows = grid.len();
    let cols = grid[0].len();
    let (start_robots, shelters) = extract_entities(grid);

    if start_robots.is_empty() {
        return 0;
    }

    let all_on_shelters = |state: &[Coord]| state.iter().all(|&(r, c)| grid[r][c] == b'S');
    if all_on_shelters(&start_robots) {
        return 0;
    }

    let mut dist_cache: HashMap<Coord, HashMap<Coord, usize>> = HashMap::new();
    let h0 = heuristic(&start_robots, &shelters, grid, &mut dist_cache)
        .expect("No valid shelter assignment exists for region");

    let mut open = BinaryHeap::new();
    open.push((Reverse(h0), 0usize, start_robots.clone()));

    let mut best_g: HashMap<Vec<Coord>, usize> = HashMap::new();
    best_g.insert(start_robots, 0);

    while let Some((_, g, state)) = open.pop() {
        if g > *best_g.get(&state).unwrap_or(&usize::MAX) {
            continue;
        }
        if all_on_shelters(&state) {
            return g as u128;
        }

        let occupied: HashSet<Coord> = state.iter().copied().collect();

        for i in 0..state.len() {
            for dir in Dir::ALL {
                let Some(next) = dir.step(state[i], rows, cols) else {
                    continue;
                };
                if grid[next.0][next.1] == b'#' || occupied.contains(&next) {
                    continue;
                }

                let mut next_state = state.clone();
                next_state[i] = next;
                next_state.sort_unstable();

                let next_g = g + 1;
                if next_g < *best_g.get(&next_state).unwrap_or(&usize::MAX) {
                    best_g.insert(next_state.clone(), next_g);
                    if let Some(h) = heuristic(&next_state, &shelters, grid, &mut dist_cache) {
                        open.push((Reverse(next_g + h), next_g, next_state));
                    }
                }
            }
        }
    }

    panic!("Part 1 A* failed to find a solution for a region");
}

/// Computes shortest distance from every non-crystal cell to the nearest shelter `S`.
fn nearest_shelter_distances(grid: &Grid) -> Vec<usize> {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut dist = vec![usize::MAX; rows * cols];
    let mut queue = VecDeque::new();

    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            if ch == b'S' {
                let idx = r * cols + c;
                dist[idx] = 0;
                queue.push_back((r, c));
            }
        }
    }

    while let Some((r, c)) = queue.pop_front() {
        let d = dist[r * cols + c];
        for dir in Dir::ALL {
            if let Some((nr, nc)) = dir.step((r, c), rows, cols) {
                let n_idx = nr * cols + nc;
                if grid[nr][nc] != b'#' && dist[n_idx] == usize::MAX {
                    dist[n_idx] = d + 1;
                    queue.push_back((nr, nc));
                }
            }
        }
    }

    dist
}

fn broadcast_step_flat(
    grid: &Grid,
    state: &[usize],
    dir: Dir,
    occupied_scratch: &mut [u8],
) -> Vec<usize> {
    let rows = grid.len();
    let cols = grid[0].len();

    let mut ordered = state.to_vec();
    match dir {
        Dir::Up => ordered.sort_by_key(|&idx| (idx / cols, idx % cols)),
        Dir::Down => ordered.sort_by_key(|&idx| (Reverse(idx / cols), idx % cols)),
        Dir::Left => ordered.sort_by_key(|&idx| (idx % cols, idx / cols)),
        Dir::Right => ordered.sort_by_key(|&idx| (Reverse(idx % cols), idx / cols)),
    }

    for &idx in &ordered {
        occupied_scratch[idx] = 1;
    }

    let mut next_state = Vec::with_capacity(ordered.len());
    for idx in ordered {
        let r = idx / cols;
        let c = idx % cols;
        let moved_idx = match dir.step((r, c), rows, cols) {
            Some((nr, nc)) => {
                let n_idx = nr * cols + nc;
                if grid[nr][nc] != b'#' && occupied_scratch[n_idx] == 0 {
                    occupied_scratch[idx] = 0;
                    occupied_scratch[n_idx] = 1;
                    n_idx
                } else {
                    idx
                }
            }
            None => idx,
        };
        next_state.push(moved_idx);
    }

    for &idx in &next_state {
        occupied_scratch[idx] = 0;
    }

    next_state.sort_unstable();
    next_state
}

fn broadcast_heuristic(state: &[usize], shelter_dist: &[usize]) -> Option<usize> {
    let mut max_d = 0usize;
    for &idx in state {
        let d = shelter_dist[idx];
        if d == usize::MAX {
            return None;
        }
        if d > max_d {
            max_d = d;
        }
    }
    Some(max_d)
}

fn min_broadcast_instructions(grid: &Grid, region_num: usize, total_regions: usize) -> u128 {
    let started = Instant::now();
    let rows = grid.len();
    let cols = grid[0].len();
    let (start_robots_rc, _shelters) = extract_entities(grid);

    if start_robots_rc.is_empty() {
        return 0;
    }

    let shelter_dist = nearest_shelter_distances(grid);
    let start_state: Vec<usize> = start_robots_rc.iter().map(|&(r, c)| r * cols + c).collect();

    let all_on_shelters = |state: &[usize]| state.iter().all(|&idx| shelter_dist[idx] == 0);
    if all_on_shelters(&start_state) {
        return 0;
    }

    let h0 = broadcast_heuristic(&start_state, &shelter_dist)
        .expect("A robot cannot reach any shelter in this region");

    let mut open = BinaryHeap::new();
    open.push((Reverse(h0), 0usize, start_state.clone()));

    let mut best_g: HashMap<Vec<usize>, usize> = HashMap::new();
    best_g.insert(start_state, 0);

    let mut occupied_scratch = vec![0u8; rows * cols];
    let mut popped = 0usize;

    while let Some((_, g, state)) = open.pop() {
        if g > *best_g.get(&state).unwrap_or(&usize::MAX) {
            continue;
        }
        popped += 1;

        if all_on_shelters(&state) {
            eprintln!(
                "[Part 2] Region {region_num}/{total_regions} ({} robots): {} steps in {:.2?} ({} states)",
                state.len(),
                g,
                started.elapsed(),
                popped
            );
            return g as u128;
        }

        for dir in Dir::ALL {
            let next_state = broadcast_step_flat(grid, &state, dir, &mut occupied_scratch);
            let next_g = g + 1;
            if next_g < *best_g.get(&next_state).unwrap_or(&usize::MAX) {
                best_g.insert(next_state.clone(), next_g);
                if let Some(h) = broadcast_heuristic(&next_state, &shelter_dist) {
                    open.push((Reverse(next_g + h), next_g, next_state));
                }
            }
        }
    }

    panic!("Part 2 A* failed to find a broadcast solution for region {region_num}");
}

pub fn part_one(regions: &[Grid]) -> u128 {
    regions.iter().map(min_individual_instructions).product()
}

pub fn part_two(regions: &[Grid]) -> u128 {
    let total = regions.len();
    regions
        .iter()
        .enumerate()
        .map(|(i, r)| min_broadcast_instructions(r, i + 1, total))
        .product()
}

pub fn solve() {
    let content = fs::read_to_string(INPUT).expect("Failed to read input file");
    let regions = parse_regions(&content);

    println!("Part 1 product: {}", part_one(&regions));
    println!("Part 2 product: {}", part_two(&regions));
}
