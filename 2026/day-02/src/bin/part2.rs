use aoc_lib::read_lines;
use std::collections::HashMap;
use std::println;

fn rearrange_program(program: Vec<char>) -> Vec<char> {
    // Start r
    // r -> r 6
    // r -> v 5
    // v -> v 6
    // v -> b 5
    // b -> b 6
    // b -> g 5
    // g -> g 6
    // g -> y 5
    // y -> y 6
    // y -> o 5
    // o -> o 6

    // Count each waypoint
    let mut waypoint_count: HashMap<char, u64> =
        HashMap::from([('r', 0), ('o', 0), ('y', 0), ('g', 0), ('b', 0), ('v', 0)]);
    for i in program {
        *waypoint_count.entry(i).or_insert(0) += 1;
    }
    println!("Counts: {:?}", waypoint_count);

    // Compose new program
    let mut program: Vec<char> = Vec::new();
    let order: Vec<char> = vec!['r', 'v', 'b', 'g', 'y', 'o'];

    for i in order {
        program.extend(vec![i; *waypoint_count.get(&i).unwrap() as usize]);
    }
    program
}

fn get_distance_between_waypoints(start: &char, dest: &char) -> u64 {
    let order = ['r', 'o', 'y', 'g', 'b', 'v'];

    let start_index = order.iter().position(|&x| x == *start).unwrap();
    let dest_index = order.iter().position(|&x| x == *dest).unwrap();

    println!(
        "{} Start index: {} | {} Dest index: {}",
        start, start_index, dest, dest_index
    );
    if start_index == dest_index {
        order.len() as u64
    } else if dest_index > start_index {
        (dest_index - start_index) as u64
    } else {
        ((order.len() - start_index) + dest_index) as u64
    }
}

fn main() {
    let lines = read_lines("./src/bin/input1.txt");

    let program: Vec<char> = lines.first().unwrap().chars().collect();
    println!("Program: {:?}", program);

    let new_program = rearrange_program(program);

    let mut number_of_steps: u64 = 0;
    let mut current_pos = 'r';

    for waypoint in &new_program {
        let distance = get_distance_between_waypoints(&current_pos, waypoint);
        println!("Distance: {}", distance);
        number_of_steps += distance;
        current_pos = *waypoint;
    }

    println!("Number of steps: {}", number_of_steps);
}
