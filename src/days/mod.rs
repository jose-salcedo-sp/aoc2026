#[path = "day-1/mod.rs"]
pub mod day_1;
#[path = "day-2/mod.rs"]
pub mod day_2;
#[path = "day-3/mod.rs"]
pub mod day_3;
#[path = "day-4/mod.rs"]
pub mod day_4;
#[path = "day-5/mod.rs"]
pub mod day_5;
#[path = "day-6/mod.rs"]
pub mod day_6;
#[path = "day-7/mod.rs"]
pub mod day_7;
#[path = "day-8/mod.rs"]
pub mod day_8;
#[path = "day-9/mod.rs"]
pub mod day_9;
#[path = "day-10/mod.rs"]
pub mod day_10;
#[path = "day-11/mod.rs"]
pub mod day_11;
#[path = "day-12/mod.rs"]
pub mod day_12;
#[path = "day-13/mod.rs"]
pub mod day_13;
#[path = "day-14/mod.rs"]
pub mod day_14;
#[path = "day-15/mod.rs"]
pub mod day_15;
#[path = "day-16/mod.rs"]
pub mod day_16;
#[path = "day-17/mod.rs"]
pub mod day_17;
#[path = "day-18/mod.rs"]
pub mod day_18;
#[path = "day-19/mod.rs"]
pub mod day_19;
#[path = "day-20/mod.rs"]
pub mod day_20;
#[path = "day-21/mod.rs"]
pub mod day_21;
#[path = "day-22/mod.rs"]
pub mod day_22;
#[path = "day-23/mod.rs"]
pub mod day_23;
#[path = "day-24/mod.rs"]
pub mod day_24;
#[path = "day-25/mod.rs"]
pub mod day_25;

pub fn run(day: u8, part: u8) {
    match (day, part) {
        (1, 1) => day_1::part_1::solution(),
        (1, 2) => day_1::part_2::solution(),
        (2, 1) => day_2::part_1::solution(),
        (2, 2) => day_2::part_2::solution(),
        (3, 1) => day_3::part_1::solution(),
        (3, 2) => day_3::part_2::solution(),
        (4, 1) => day_4::part_1::solution(),
        (4, 2) => day_4::part_2::solution(),
        (5, 1) => day_5::part_1::solution(),
        (5, 2) => day_5::part_2::solution(),
        (6, 1) => day_6::part_1::solution(),
        (6, 2) => day_6::part_2::solution(),
        (7, 1) => day_7::part_1::solution(),
        (7, 2) => day_7::part_2::solution(),
        (8, 1) => day_8::part_1::solution(),
        (8, 2) => day_8::part_2::solution(),
        (9, 1) => day_9::part_1::solution(),
        (9, 2) => day_9::part_2::solution(),
        (10, 1) => day_10::part_1::solution(),
        (10, 2) => day_10::part_2::solution(),
        (11, 1) => day_11::part_1::solution(),
        (11, 2) => day_11::part_2::solution(),
        (12, 1) => day_12::part_1::solution(),
        (12, 2) => day_12::part_2::solution(),
        (13, 1) => day_13::part_1::solution(),
        (13, 2) => day_13::part_2::solution(),
        (14, 1) => day_14::part_1::solution(),
        (14, 2) => day_14::part_2::solution(),
        (15, 1) => day_15::part_1::solution(),
        (15, 2) => day_15::part_2::solution(),
        (16, 1) => day_16::part_1::solution(),
        (16, 2) => day_16::part_2::solution(),
        (17, 1) => day_17::part_1::solution(),
        (17, 2) => day_17::part_2::solution(),
        (18, 1) => day_18::part_1::solution(),
        (18, 2) => day_18::part_2::solution(),
        (19, 1) => day_19::part_1::solution(),
        (19, 2) => day_19::part_2::solution(),
        (20, 1) => day_20::part_1::solution(),
        (20, 2) => day_20::part_2::solution(),
        (21, 1) => day_21::part_1::solution(),
        (21, 2) => day_21::part_2::solution(),
        (22, 1) => day_22::part_1::solution(),
        (22, 2) => day_22::part_2::solution(),
        (23, 1) => day_23::part_1::solution(),
        (23, 2) => day_23::part_2::solution(),
        (24, 1) => day_24::part_1::solution(),
        (24, 2) => day_24::part_2::solution(),
        (25, 1) => day_25::part_1::solution(),
        (25, 2) => day_25::part_2::solution(),
        _ => eprintln!("invalid day ({day}) or part ({part}); use day 1–25 and part 1 or 2"),
    }
}