
use std::collections::HashMap;

pub fn solution() {
    let input = include_str!("./input.txt");
    let mut map: HashMap<usize, usize> = HashMap::new();

    input.lines().into_iter().for_each(|line| {
        let n = line.parse::<usize>().expect("This should be parseable lol");
        *map.entry(n).or_insert(0) += 1;
    });

    let mut sorted: Vec<_> = map.iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(b.1));

    let res = sorted.iter().take(3).fold(1, |acc, entry| acc * (*entry.0));

    println!("{res}");
}
