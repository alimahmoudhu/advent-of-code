use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::println;

fn main() {
    // Reading the input file
    let path = Path::new("./input.txt");
    let mut file = File::open(path).unwrap();

    let mut input = String::new();
    file.read_to_string(&mut input).unwrap();

    // Calculating the distance
    let points: Vec<char> = input.trim().chars().collect();

    let pts_map: HashMap<char, i32> =
        HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]);

    let mut distance: i32 = 0;

    for (idx, point) in points.iter().enumerate() {
        let prev_char: char = match idx {
            0 => 'r',
            _ => points[idx - 1],
        };

        let prev_order = pts_map.get(&prev_char).unwrap();
        let next_order = pts_map.get(point).unwrap();

        distance += match (*next_order - *prev_order).rem_euclid(6) {
            0 => 6, // If the diff is 0 then we're looping around the same point which will take 6 steps
            n => n,
        };
    }

    println!("answer: {distance}");
}
