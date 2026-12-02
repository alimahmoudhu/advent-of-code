use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::Path;

fn main() {
    // Reading input file
    let path = Path::new("./input.txt");
    let mut file = File::open(path).unwrap();

    let mut input = String::new();

    file.read_to_string(&mut input).unwrap();

    let input: Vec<char> = input.trim().chars().collect();

    // Creating a map of each waypoint count
    let mut pts_count: HashMap<char, i32> = HashMap::new();

    for ch in input {
        pts_count
            .entry(ch)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    println!("waypoints count: {pts_count:?}");

    // Calculating max distance
    let mut max_distance = 0;

    // As we start from a red 'r' waypoint, Then the maximum distance to get from there is to loop back to 'r',
    // Then we move to the rest of the waypoints in a reverse order to maximize the distance
    let points = ['r', 'v', 'b', 'g', 'y', 'o'];

    for ch in points {
        /*
           For each character we increase the distance by count * 6 - 1.
           (count * 6) because once we're on some point the max distance is to loop over this point (i.e. b -> b) which takes 6 steps.
           The we subtract 1 from the result as for us to reach this point we will move from some other point which will cost us 5 steps instead of 6.
           If we have a missing waypoint (y in this case) we should subtract an extra 1 because it will be shorter distance to move from the last point we're at to the new point after the missing one.
           Example:
            we have v count = 181. so max distance we can travel from v is 6 * 181 = 1086,
            but we also for us to travel to v from 'r' we will take only 5 steps so we subtract -1 from the result
        */
        match pts_count.get(&ch) {
            Some(count) => max_distance += (count * 6) - 1,
            None => max_distance -= 1,
        }
    }

    // If there's 'r' points we should increase the distance by one because unlike other points we start from an 'r' point so we don't need to decrease the distance by -1 as we do with all the other points.
    if let Some(_) = pts_count.get(&'r') {
        max_distance += 1;
    }

    println!("answer: {max_distance}");
}
