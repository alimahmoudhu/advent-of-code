use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::println;

fn main() {
    // Reading input file
    let path = Path::new("./input.txt");
    let file = File::open(path).unwrap();

    // Constructing a 2D matrix of the input
    let mut matrix: Vec<Vec<char>> = Vec::new();

    for line in BufReader::new(&file).lines() {
        let row: Vec<char> = line.unwrap().trim().chars().collect();
        matrix.push(row);
    }

    // Counting the squares
    let mut square_counter: u32 = 0;

    let m = matrix.len();
    let n = matrix[0].len();

    for r in 0..(m - 1) {
        for c in 0..(n - 1) {
            if matrix[r][c] != '#' {
                continue;
            }

            for k in (c + 1)..n {
                let gap = k - c;
                if r + gap >= m || c + gap >= n {
                    continue;
                }

                if matrix[r][c + gap] == '#'
                    && matrix[r + gap][c] == '#'
                    && matrix[r + gap][c + gap] == '#'
                {
                    square_counter += 1;
                }
            }
        }
    }

    println!("answer: {square_counter}");
}
