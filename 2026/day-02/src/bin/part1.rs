use aoc_lib::read_lines;
use std::println;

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

    let mut number_of_steps: u64 = 0;
    let mut current_pos = 'r';

    for waypoint in &program {
        let distance = get_distance_between_waypoints(&current_pos, waypoint);
        println!("Distance: {}", distance);
        number_of_steps += distance;
        current_pos = *waypoint;
    }

    println!("Number of steps: {}", number_of_steps);
}
