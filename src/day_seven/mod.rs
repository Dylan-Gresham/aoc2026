use std::collections::HashMap;
use std::fmt;
use std::fs;

const INPUT: &str = "inputs/day_seven.txt";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rat {
    num: i128,
    den: i128,
}

impl Rat {
    const ZERO: Self = Self { num: 0, den: 1 };
    const ONE: Self = Self { num: 1, den: 1 };

    fn new(num: i128, den: i128) -> Self {
        assert_ne!(den, 0, "Division by zero in Rat");

        if num == 0 {
            return Self::ZERO;
        }

        let sign = if den < 0 { -1 } else { 1 };
        let n = num * sign;
        let d = den * sign;
        let g = gcd(n.unsigned_abs(), d.unsigned_abs()) as i128;

        Self {
            num: n / g,
            den: d / g,
        }
    }

    fn from_i64(n: i64) -> Self {
        Self {
            num: n as i128,
            den: 1,
        }
    }

    fn is_zero(self) -> bool {
        self.num == 0
    }

    fn _add(self, rhs: Self) -> Self {
        Self::new(self.num * rhs.den + rhs.num * self.den, self.den * rhs.den)
    }

    fn sub(self, rhs: Self) -> Self {
        Self::new(self.num * rhs.den - rhs.num * self.den, self.den * rhs.den)
    }

    fn mul(self, rhs: Self) -> Self {
        Self::new(self.num * rhs.num, self.den * rhs.den)
    }

    fn div(self, rhs: Self) -> Self {
        Self::new(self.num * rhs.den, self.den * rhs.num)
    }
}

impl fmt::Display for Rat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }

    a
}

fn parse_pair(s: &str) -> (i64, i64) {
    let (x_str, y_str) = s
        .trim()
        .split_once(',')
        .unwrap_or_else(|| panic!("Invalid coordinate pair: '{s}'"));

    let x: i64 = x_str
        .trim()
        .parse()
        .unwrap_or_else(|e| panic!("Invalid X '{x_str}': {e}"));

    let y: i64 = y_str
        .trim()
        .parse()
        .unwrap_or_else(|e| panic!("Invalid Y '{y_str}': {e}"));

    (x, y)
}

#[derive(Clone, Debug)]
enum Equation {
    At {
        name: String,
        x: i64,
        y: i64,
    },
    Offset {
        name: String,
        from: String,
        dx: i64,
        dy: i64,
    },
    Between {
        name: String,
        a: String,
        b: String,
    },
}

fn parse_equations(input: &str) -> (Vec<Equation>, HashMap<String, usize>) {
    let mut eqs = Vec::new();
    let mut var_ids: HashMap<String, usize> = HashMap::new();

    let mut intern = |name: &str| {
        let next_id = var_ids.len();
        *var_ids.entry(name.to_string()).or_insert(next_id)
    };

    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (name, rest) = line
            .split_once(" is ")
            .unwrap_or_else(|| panic!("Malformed instruction: '{line}'"));

        let name = name.trim();
        let rest = rest.trim();

        intern(name);

        if let Some(coords) = rest.strip_prefix("at ") {
            let (x, y) = parse_pair(coords);

            eqs.push(Equation::At {
                name: name.to_string(),
                x,
                y,
            });
        } else if let Some(pair) = rest.strip_prefix("between ") {
            let (a, b) = pair
                .split_once(" and ")
                .unwrap_or_else(|| panic!("Malformed 'between' instruction: '{line}'"));

            let a = a.trim();
            let b = b.trim();

            intern(a);
            intern(b);

            eqs.push(Equation::Between {
                name: name.to_string(),
                a: a.to_string(),
                b: b.to_string(),
            });
        } else if let Some((offset, from)) = rest.split_once(" from ") {
            let (dx, dy) = parse_pair(offset);
            let from = from.trim();

            intern(from);

            eqs.push(Equation::Offset {
                name: name.to_string(),
                from: from.to_string(),
                dx,
                dy,
            });
        } else {
            panic!("Unrecognized rule format: '{line}'");
        }
    }

    (eqs, var_ids)
}

fn solve_system(eqs: &[Equation], var_ids: &HashMap<String, usize>) -> HashMap<String, (Rat, Rat)> {
    let n_vars = var_ids.len();
    let n_cols = n_vars + 2;
    let mut mat: Vec<Vec<Rat>> = Vec::with_capacity(eqs.len());

    for eq in eqs {
        let mut row = vec![Rat::ZERO; n_cols];
        match eq {
            Equation::At { name, x, y } => {
                row[var_ids[name]] = Rat::ONE;
                row[n_vars] = Rat::from_i64(*x);
                row[n_vars + 1] = Rat::from_i64(*y);
            }
            Equation::Offset { name, from, dx, dy } => {
                row[var_ids[name]] = Rat::ONE;
                row[var_ids[from]] = Rat::from_i64(-1);
                row[n_vars] = Rat::from_i64(*dx);
                row[n_vars + 1] = Rat::from_i64(*dy);
            }
            Equation::Between { name, a, b } => {
                row[var_ids[name]] = Rat::from_i64(2);
                row[var_ids[a]] = Rat::from_i64(-1);
                row[var_ids[b]] = Rat::from_i64(-1);
            }
        }

        mat.push(row);
    }

    let n_rows = mat.len();
    let mut pivot_row = 0;

    for col in 0..n_vars {
        if pivot_row >= n_rows {
            break;
        }

        let Some(sel) = (pivot_row..n_rows).find(|&r| !mat[r][col].is_zero()) else {
            continue;
        };

        mat.swap(pivot_row, sel);

        let pivot_val = mat[pivot_row][col];
        if pivot_val != Rat::ONE {
            for c in col..n_cols {
                mat[pivot_row][c] = mat[pivot_row][c].div(pivot_val);
            }
        }

        let nz_cols: Vec<(usize, Rat)> = (col..n_cols)
            .filter_map(|c| {
                let v = mat[pivot_row][c];
                if v.is_zero() { None } else { Some((c, v)) }
            })
            .collect();

        for r in 0..n_rows {
            if r == pivot_row {
                continue;
            }

            let factor = mat[r][col];
            if factor.is_zero() {
                continue;
            }

            for &(c, pv) in &nz_cols {
                mat[r][c] = mat[r][c].sub(factor.mul(pv));
            }
        }

        pivot_row += 1;
    }

    let id_to_name: Vec<&str> = {
        let mut v = vec![""; n_vars];

        for (name, &id) in var_ids {
            v[id] = name.as_str();
        }

        v
    };

    let mut solved = HashMap::new();
    for row in &mat {
        let mut pivot_col = None;
        let mut unique = true;

        for col in 0..n_vars {
            if !row[col].is_zero() {
                if pivot_col.is_none() && row[col] == Rat::ONE {
                    pivot_col = Some(col);
                } else {
                    unique = false;
                    break;
                }
            }
        }

        if unique {
            if let Some(col) = pivot_col {
                let name = id_to_name[col];
                let rx = row[n_vars];
                let ry = row[n_vars + 1];

                if rx.den != 1 || ry.den != 1 {
                    eprintln!("Note: '{name}' solved to rational ({rx}, {ry})");
                }

                solved.insert(name.to_string(), (rx, ry));
            }
        }
    }

    solved
}

fn format_target(target: &str, solved: &HashMap<String, (Rat, Rat)>) -> String {
    match solved.get(target) {
        Some((x, y)) => format!("{x},{y}"),
        None => format!("unresolved ({target})"),
    }
}

fn part_one(solved: &HashMap<String, (Rat, Rat)>) -> String {
    format_target("SHOVEL", solved)
}

fn part_two(solved: &HashMap<String, (Rat, Rat)>) -> String {
    format_target("X", solved)
}

pub fn solve() {
    let content = fs::read_to_string(INPUT).expect("Failed to read input file");
    let (eqs, var_ids) = parse_equations(&content);
    let solved = solve_system(&eqs, &var_ids);

    println!("Part 1 SHOVEL coordinates: {}", part_one(&solved));
    println!("Part 2 X coordinates: {}", part_two(&solved));
}
