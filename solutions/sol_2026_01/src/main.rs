use std::collections::HashMap;

fn calculate_freq(input: &[u8]) -> HashMap<u16, usize> {
    input
        .split(|b| *b == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| atoi::atoi::<u16>(line).expect("Line was not a valid number"))
        .fold(HashMap::new(), |mut map, n| {
            *map.entry(n).or_insert(0) += 1;
            map
        })
}

fn product_of_first_three(entries: &[(u16, usize)]) -> u64 {
    entries.iter().take(3).map(|e| u64::from(e.0)).product()
}

fn main() {
    let input = include_bytes!("../data.txt");

    let freq = calculate_freq(input);
    let mut entries: Vec<(u16, usize)> = freq.into_iter().collect();

    entries.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let most = product_of_first_three(&entries);

    entries.sort_unstable_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    let least = product_of_first_three(&entries);

    println!("(2026 - Day 1) --- {most}, {least}");
}
