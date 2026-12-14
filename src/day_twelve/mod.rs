use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

const INPUT: &str = "inputs/day_twelve.txt";

const ROOT: char = 'T';
const EXPANSIONS: u32 = 8;

const NORTH: u8 = 0;
const SOUTH: u8 = 1;
const WEST: u8 = 2;
const EAST: u8 = 3;

type Port = (u8, u64);
type Links = HashMap<Port, HashMap<Port, u64>>;

struct Room {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<u8>>,
}

struct Schematic {
    n: usize,
    rooms: HashMap<char, Room>,
}

pub fn solve() {
    let content = std::fs::read_to_string(INPUT).expect("failed to read input file");
    let schematic = parse(&content);

    println!("Solution: {}", shortest_path(&schematic, EXPANSIONS));
}

fn parse(input: &str) -> Schematic {
    let mut rooms = HashMap::new();
    let mut n = 0;
    let mut current: Option<(char, Vec<&str>)> = None;

    let mut finish = |entry: Option<(char, Vec<&str>)>, n: &mut usize| {
        if let Some((name, lines)) = entry {
            let size = lines.len() / 2;
            *n = size;
            let recursive = lines[..size].iter().map(|l| l.chars().collect()).collect();
            let mundane = lines[size..].iter().map(|l| l.bytes().collect()).collect();
            rooms.insert(name, Room { recursive, mundane });
        }
    };

    for line in input.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("Room \"") {
            finish(current.take(), &mut n);
            let name = rest.chars().next().expect("room name");
            current = Some((name, Vec::new()));
        } else if !line.is_empty() {
            if let Some((_, lines)) = current.as_mut() {
                lines.push(line);
            }
        }
    }

    finish(current.take(), &mut n);
    assert!(rooms.contains_key(&ROOT), "schematic has no room {ROOT:?}");

    Schematic { n, rooms }
}

fn tile_links(mundane: &[Vec<u8>]) -> Links {
    let n = mundane.len();
    let door = |mut cells: Vec<(usize, usize)>| -> Option<(usize, usize)> {
        cells.drain(..).find(|&(r, c)| mundane[r][c] == b'.')
    };

    let doors: [Option<(usize, usize)>; 4] = [
        door((0..n).map(|c| (0, c)).collect()),
        door((0..n).map(|c| (n - 1, c)).collect()),
        door((0..n).map(|r| (r, 0)).collect()),
        door((0..n).map(|r| (r, n - 1)).collect()),
    ];

    let mut links = Links::new();
    for from in 0..4u8 {
        let Some(start) = doors[from as usize] else {
            continue;
        };

        let mut dist = vec![vec![u64::MAX; n]; n];
        dist[start.0][start.1] = 0;
        let mut queue = VecDeque::from([start]);

        while let Some((r, c)) = queue.pop_front() {
            let d = dist[r][c];
            let neighbours = [
                (r.wrapping_sub(1), c),
                (r + 1, c),
                (r, c.wrapping_sub(1)),
                (r, c + 1),
            ];

            for (nr, nc) in neighbours {
                if nr < n && nc < n && mundane[nr][nc] == b'.' && dist[nr][nc] == u64::MAX {
                    dist[nr][nc] = d + 1;
                    queue.push_back((nr, nc));
                }
            }
        }

        let reachable: HashMap<Port, u64> = (0..4u8)
            .filter(|&to| to != from)
            .filter_map(|to| {
                let (r, c) = doors[to as usize]?;
                (dist[r][c] != u64::MAX).then_some(((to, 0), dist[r][c]))
            })
            .collect();

        if !reachable.is_empty() {
            links.insert((from, 0), reachable);
        }
    }

    links
}

fn expand(schematic: &Schematic, prev: &HashMap<char, Links>, depth: u32) -> HashMap<char, Links> {
    let n = schematic.n;
    let width = (n as u64).pow(depth - 1);

    schematic
        .rooms
        .iter()
        .map(|(&name, room)| {
            let mut ids: HashMap<(usize, usize, Port), usize> = HashMap::new();
            let mut keys: Vec<(usize, usize, Port)> = Vec::new();
            let mut adj: Vec<Vec<(usize, u64)>> = Vec::new();
            let mut id_of = |key: (usize, usize, Port),
                             ids: &mut HashMap<_, _>,
                             adj: &mut Vec<Vec<(usize, u64)>>|
             -> usize {
                *ids.entry(key).or_insert_with(|| {
                    keys.push(key);
                    adj.push(Vec::new());
                    keys.len() - 1
                })
            };

            for r in 0..n {
                for c in 0..n {
                    let child = &prev[&room.recursive[r][c]];

                    for (&p, targets) in child {
                        let a = id_of((r, c, p), &mut ids, &mut adj);

                        for (&q, &w) in targets {
                            let b = id_of((r, c, q), &mut ids, &mut adj);
                            adj[a].push((b, w));
                        }

                        let (side, i) = p;
                        let neighbour = match side {
                            EAST if c + 1 < n => Some((r, c + 1, WEST)),
                            SOUTH if r + 1 < n => Some((r + 1, c, NORTH)),
                            _ => None,
                        };

                        if let Some((nr, nc, nside)) = neighbour {
                            let other = &prev[&room.recursive[nr][nc]];

                            if other.contains_key(&(nside, i)) {
                                let b = id_of((nr, nc, (nside, i)), &mut ids, &mut adj);
                                adj[a].push((b, 1));
                                adj[b].push((a, 1));
                            }
                        }
                    }
                }
            }

            let boundary = |&(r, c, (side, i)): &(usize, usize, Port)| -> Option<Port> {
                match side {
                    NORTH if r == 0 => Some((NORTH, c as u64 * width + i)),
                    SOUTH if r == n - 1 => Some((SOUTH, c as u64 * width + i)),
                    WEST if c == 0 => Some((WEST, r as u64 * width + i)),
                    EAST if c == n - 1 => Some((EAST, r as u64 * width + i)),
                    _ => None,
                }
            };

            let boundary_ports: Vec<Option<Port>> = keys.iter().map(boundary).collect();

            let mut links = Links::new();
            for (start, port) in boundary_ports.iter().enumerate() {
                let Some(port) = *port else { continue };
                let mut dist = vec![u64::MAX; keys.len()];
                dist[start] = 0;
                let mut heap = BinaryHeap::from([Reverse((0u64, start))]);

                while let Some(Reverse((d, u))) = heap.pop() {
                    if d > dist[u] {
                        continue;
                    }

                    for &(v, w) in &adj[u] {
                        if d + w < dist[v] {
                            dist[v] = d + w;
                            heap.push(Reverse((d + w, v)));
                        }
                    }
                }

                let reachable: HashMap<Port, u64> = boundary_ports
                    .iter()
                    .enumerate()
                    .filter(|&(v, _)| v != start && dist[v] != u64::MAX)
                    .filter_map(|(v, p)| Some((((*p)?), dist[v])))
                    .collect();

                if !reachable.is_empty() {
                    links.insert(port, reachable);
                }
            }

            (name, links)
        })
        .collect()
}

fn shortest_path(schematic: &Schematic, expansions: u32) -> u64 {
    let mut level: HashMap<char, Links> = schematic
        .rooms
        .iter()
        .map(|(&name, room)| (name, tile_links(&room.mundane)))
        .collect();

    for depth in 1..=expansions + 1 {
        level = expand(schematic, &level, depth);
    }

    level[&ROOT]
        .iter()
        .filter(|((side, _), _)| *side == WEST)
        .flat_map(|(_, targets)| targets.iter())
        .filter(|((side, _), _)| *side == EAST)
        .map(|(_, &d)| d)
        .min()
        .expect("no path from the left edge to the right edge")
}
