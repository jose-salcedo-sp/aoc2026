mod days;

use clap::Parser;

#[derive(Parser)]
#[command(name = "aoc-2026", about = "Advent of Code 2026 solutions")]
struct Args {
    /// Puzzle day (1–25)
    #[arg(long)]
    day: u8,

    /// Puzzle part (1 or 2)
    #[arg(long, default_value_t = 1)]
    part: u8,
}

fn main() {
    let args = Args::parse();
    days::run(args.day, args.part);
}