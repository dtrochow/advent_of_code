use aoc_lib::{read_lines, Point};
use std::{cmp::min, println};

type Matrix = Vec<Vec<char>>;

fn is_square(point: Point, matrix: &Matrix, side_size: i64) -> bool {
    matrix[point.x as usize][point.y as usize] == '#'
        && matrix[(point.x + side_size) as usize][point.y as usize] == '#'
        && matrix[point.x as usize][(point.y + side_size) as usize] == '#'
        && matrix[(point.x + side_size) as usize][(point.y + side_size) as usize] == '#'
}

fn get_max_side_size(point: Point, matrix: &Matrix) -> usize {
    min(
        matrix.len() - (point.x as usize),
        matrix.first().unwrap().len() - (point.y as usize),
    )
}

/*   Y ->
   X
   |
   v
*/
fn get_number_of_squares(point: Point, matrix: &Matrix) -> u64 {
    let max_side_size = get_max_side_size(point, matrix);

    let mut number_od_squares: u64 = 0;
    for side_size in 1..max_side_size {
        if is_square(point, matrix, side_size as i64) {
            number_od_squares += 1
        };
    }
    number_od_squares
}

fn main() {
    let lines = read_lines("./src/bin/input1.txt");

    let matrix: Matrix = lines.iter().map(|r| r.chars().collect()).collect();

    let mut number_of_squares: u64 = 0;

    for (x, row) in matrix.iter().enumerate() {
        for (y, element) in row.iter().enumerate() {
            if *element == '#' {
                let point = Point {
                    x: x as i64,
                    y: y as i64,
                };

                number_of_squares += get_number_of_squares(point, &matrix);
            }
        }
    }

    println!("Number of squares: {}", number_of_squares);
}
