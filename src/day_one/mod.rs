use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub const INPUT_FILE: &str = "inputs/day_one.txt";

fn part_one() {
    let mut counts: HashMap<usize, usize> = HashMap::new();

    let file = File::open(INPUT_FILE).expect("Failed to open input file");
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        let number: usize = line.trim().parse().expect("Failed to parse number");
        *counts.entry(number).or_insert(0) += 1;
    }

    let mut sorted: Vec<(&usize, &usize)> = counts.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));

    let top_three: Vec<usize> = sorted
        .clone()
        .into_iter()
        .take(3)
        .map(|(&id, _)| id)
        .collect();

    println!("Top three IDs: {:?}", top_three);
    println!(
        "Product of top three IDs: {}\n",
        top_three.iter().product::<usize>()
    );

    let bot_three: Vec<usize> = sorted
        .into_iter()
        .rev()
        .take(3)
        .map(|(&id, _)| id)
        .collect();

    println!("Bottom three IDs: {:?}", bot_three);
    println!(
        "Product of bottom three IDs: {}",
        bot_three.iter().product::<usize>()
    );
}

pub fn solve() {
    part_one();
}
