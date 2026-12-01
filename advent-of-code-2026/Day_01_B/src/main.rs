use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

const INPUT_FILE_PATH: &str = "./input.txt";

fn main() {
    // Reading the input file
    let path = Path::new(INPUT_FILE_PATH);
    let file = match File::open(path) {
        Err(err) => panic!("can't open {}: {}", path.display(), err),
        Ok(file) => file,
    };

    // Counting the appearance of each id
    let mut counter_map: HashMap<i32, i32> = HashMap::new();

    for line in BufReader::new(file).lines() {
        let unwrapped_line = line.unwrap();
        let s = unwrapped_line.trim();

        let number: i32 = s.parse().unwrap();

        counter_map
            .entry(number)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    // Sorting the key value pairs of the counter hashmap by count in ascending order
    let mut sorted: Vec<(&i32, &i32)> = counter_map.iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(b.1));

    let least_three = &sorted[0..3];

    println!("least three ids are: {:?}", least_three);

    let answer = least_three.iter().fold(1, |acc, e| acc * e.0);

    println!("answer is: {answer}");
}
