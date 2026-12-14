mod day_eight;
mod day_eleven;
mod day_five;
mod day_four;
mod day_nine;
mod day_one;
mod day_seven;
mod day_six;
mod day_ten;
mod day_three;
mod day_twelve;
mod day_two;

fn main() {
    println!("Advent of Code - 2026");

    println!("{}", "-".repeat(60));
    println!("Day 1:\n");
    day_one::solve();

    println!("{}", "-".repeat(60));
    println!("Day 2:\n");
    day_two::solve();

    println!("{}", "-".repeat(60));
    println!("Day 3:\n");
    day_three::solve();

    println!("{}", "-".repeat(60));
    println!("Day 4:\n");
    day_four::solve();

    println!("{}", "-".repeat(60));
    println!("Day 5:\n");
    day_five::solve();

    println!("{}", "-".repeat(60));
    println!("Day 6:\n");
    day_six::solve();

    println!("{}", "-".repeat(60));
    println!("Day 7:\n");
    day_seven::solve();

    println!("{}", "-".repeat(60));
    println!("Day 8:\n");
    day_eight::solve();

    println!("{}", "-".repeat(60));
    println!("Day 9:\n");
    day_nine::solve();

    println!("{}", "-".repeat(60));
    println!("Day 10:\n");
    day_ten::solve();

    println!("{}", "-".repeat(60));
    println!("Day 11:\n");
    day_eleven::solve();

    println!("{}", "-".repeat(60));
    println!("Day 12:\n");
    day_twelve::solve();
}
