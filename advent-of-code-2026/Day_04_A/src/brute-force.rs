use itertools::{Itertools, repeat_n};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

fn main() {
    let path = Path::new("./input.txt");
    let file = fs::read_to_string(path).expect("can't find input.txt file");

    let input: Vec<Vec<char>> = file.lines().map(|l| l.trim().chars().collect()).collect();

    let mut min_op: i32 = 0;

    'main_loop: for barcode in input {
        let chars: Vec<&char> = barcode.iter().filter(|c| **c != '?').collect();
        let unique_chars_len = chars.iter().collect::<HashSet<_>>().len() as i32;
        // Minimum number of operations is 1 if we have an empty barcode, barcode with 1 char or bar code with one unique char
        if chars.len() == 0 || chars.len() == 1 || unique_chars_len == 1 {
            min_op += 1;
            continue;
        }

        // Generating every possible combinations of each possible solution size and testing them.
        for size in unique_chars_len..(barcode.len() as i32) + 1 {
            let combinations: Vec<Vec<&char>> = repeat_n(chars.iter().copied(), size as usize)
                .multi_cartesian_product()
                .collect();
            for possible_solution in combinations {
                // println!("testing perm: {perm:?} for barcode: {barcode:?}");
                if verify_solution(&possible_solution, &barcode) {
                    println!(
                        "found a solution: {possible_solution:?} with size: {size} for barcode: {barcode:?}"
                    );
                    min_op += size;
                    continue 'main_loop;
                }
            }
        }
    }

    println!("answer: {min_op}");
}

fn verify_solution(solution: &Vec<&char>, barcode: &Vec<char>) -> bool {
    let solution_length = solution.len();
    for (i, char) in solution.iter().enumerate() {
        for multiplier in 0..barcode.len() {
            let next_idx = i + multiplier * solution_length;
            if next_idx >= barcode.len() {
                continue;
            }
            // println!("char is: {char}, i: {i}, next_idx: {next_idx}");
            if barcode[next_idx] != '?' && *char != &barcode[next_idx] {
                return false;
            }
        }
    }

    true
}
