use hashbrown::HashMap;
use std::fs::read_to_string;

// This program is mostly a copy of a section of the previous puzzle for day 1. The only thing changed is that the program
// is finding minimum ids rather than maximum ids
fn main() {
    // Read from the input file
    let input: String = read_to_string("input.txt").unwrap();
    // Parse the input file
    let ids: Vec<u32> = input
        .split_whitespace()
        .map(|x| x.parse::<u32>().unwrap())
        .collect();

    // Probably would not have mattered if I used standard HashMap, but I wanted to try the more
    // efficient version
    let mut map: HashMap<_, _> = HashMap::new();
    // Go through the ids and increment their corresponding value based on the amount of times they're
    // mentioned
    for id in ids.iter() {
        let count = map.entry(id).or_insert(0);
        // Neat little deref trick here
        *count += 1;
    }

    let mut min_ids: [u32; 3] = [0, 0, 0];

    // Finds the entry with the minimum value, records the id, and removes it for the function to find the next least value
    for i in 0..min_ids.len() {
        let min_entry = map.iter().min_by_key(|(_, x)| *x);
        if let Some((entry, _)) = min_entry {
            min_ids[i] = **entry;
        }
        map.remove(&min_ids[i]);
    }

    // Prints the final output, which in this case is simply the product of all three ids
    println!("{:?}", min_ids[0] * min_ids[1] * min_ids[2]);
}
