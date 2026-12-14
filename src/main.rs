mod day_one;
mod day_two;

fn main() {
    println!("Advent of Code - 2026");
    println!("{}", "-".repeat(40));
    println!("Day 1:\n");
    day_one::solve();
    println!("{}", "-".repeat(40));
    println!("Day 2:\n");
    day_two::solve();
}
