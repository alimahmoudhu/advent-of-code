use std::fs;
use std::path::Path;

fn main() {
    // Reading input file
    let path = Path::new("./input.txt");
    let input = fs::read_to_string(path).expect("can't find input.txt file");

    // Constructing a 2D matrix of the input
    let matrix: Vec<Vec<bool>> = input
        .lines()
        .map(|l| l.trim().chars().map(|c| c == '#').collect())
        .collect();

    let rows = matrix.len() as i32;
    let cols = matrix[0].len() as i32;

    // Counting squares with rotations
    let mut square_counter = 0;
    // Looping over each row
    for y in 0..rows {
        // Looping over each col in the row
        for x in 0..cols {
            let max_size = (rows - y).min(cols - x) - 1; // max size of the square
            // Looping over every possible size `s` of a square side from this point to max square size
            for s in 1..=max_size {
                // Checking every possible rotation of that box
                // Imagine that we're rotating the box clock-wise
                for k in 0..s {
                    if is_valid_tree(&matrix, y, x + k)
                        && is_valid_tree(&matrix, y + k, x + s)
                        && is_valid_tree(&matrix, y + s, x + s - k)
                        && is_valid_tree(&matrix, y + s - k, x)
                    {
                        square_counter += 1;
                    }
                }
            }
        }
    }

    println!("answer: {square_counter}");
}

fn is_valid_tree(matrix: &Vec<Vec<bool>>, r: i32, c: i32) -> bool {
    if r < 0 || r >= matrix.len() as i32 || c < 0 || c >= (matrix[0].len()) as i32 {
        return false;
    }
    matrix[r as usize].get(c as usize) == Some(&true)
}
