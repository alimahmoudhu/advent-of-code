use std::collections::HashSet;
use std::fs;
use std::path::Path;

fn main() {
    let path = Path::new("./input.txt.og");
    let file = fs::read_to_string(path).expect("can't find input.txt file");

    let input: Vec<Vec<char>> = file.lines().map(|l| l.trim().chars().collect()).collect();

    let mut min_op: i32 = 0;

    for barcode in input {
        let chars: Vec<&char> = barcode.iter().filter(|c| **c != '?').collect();
        let unique_chars_len = chars.iter().collect::<HashSet<_>>().len();

        // Minimum number of operations is 1 if we have an empty barcode, barcode with 1 char or bar code with one unique char
        if chars.len() == 0 || chars.len() == 1 {
            min_op += 1;
            continue;
        }
        // For a barcode with `x` unique chars, Minimum solution is always of size in the range unique_chars_length -> barcode_length.
        // So we try each length for lowest to highest until we find a valid solution and that will be the minimum.
        for group_size in unique_chars_len..=barcode.len() {
            if is_valid_group_size(&barcode, group_size) {
                min_op += group_size as i32;
                break;
            }
        }
    }

    println!("answer: {min_op}");
}

fn is_valid_group_size(barcode: &Vec<char>, size: usize) -> bool {
    let mut groups: Vec<Option<char>> = vec![None; size];
    for (i, &c) in barcode.iter().enumerate() {
        if barcode[i] == '?' {
            continue;
        }

        let group_idx = i % size;

        match groups[group_idx] {
            Some(existing) => {
                // If there's a contradiction in this group, Try the next group size
                if existing != c {
                    return false;
                }
            }
            None => groups[group_idx] = Some(c),
        }
    }

    return true;
}
