use hashbrown::HashMap;
use std::fs::read_to_string;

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
    let mut max_ids: [u32; 3] = [0, 0, 0];

    // Yes, this could be simplified into a single iterator, but it is clear as it is and I don't
    // want to turn this into a complex closure situation
    //
    // Finds the top three ids with the maximum values
    #[allow(clippy::needless_range_loop)]
    for i in 0..max_ids.len() {
        // Fun iterator function that I didn't know I needed. Finds the entry with the maximum value
        let max_entry = map.iter().max_by_key(|(_, val)| *val);
        if let Some((entry, _)) = max_entry {
            max_ids[i] = **entry;
        }

        // Removes the key after completion so the max function can run again
        map.remove(&max_ids[i]);
    }

    // Print the final output, which in this case is the top three ids multiplied.
    println!("{}", max_ids[0] * max_ids[1] * max_ids[2]);
}
