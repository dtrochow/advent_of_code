use aoc_lib::read_lines;
use std::collections::HashMap;

fn main() {
    let lines = read_lines("./src/bin/input1.txt");

    let ids: Vec<u64> = lines.iter().map(|a| a.parse::<u64>().unwrap()).collect();
    let mut count: HashMap<u64, u64> = HashMap::new();

    for id in ids {
        match count.get(&id) {
            Some(n) => {
                count.insert(id, n + 1);
            }
            None => {
                count.insert(id, 1);
            }
        }
    }

    let mut vec_count: Vec<(&u64, &u64)> = count.iter().collect();
    vec_count.sort_by(|a, b| b.1.cmp(a.1));

    println!("Vec count: {:?}", vec_count);
    println!(
        "Answer: {}",
        vec_count[0].0 * vec_count[1].0 * vec_count[2].0
    );
}
