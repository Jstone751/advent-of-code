#![feature(string_into_chars)]

use std::fs::read_to_string;
fn main() {
    let mut current_char = 'r';
    let char_order: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    // Found this cool method to auto convert a String into an iterator of chars
    let input = read_to_string("input.txt").unwrap().into_chars();


    let mut total = 0;
    // Loop over every char in the input
    for i in input {
        // Get the current and target positions according to the char array above
        let target_pos = char_order.iter().position(|&c| c == i).unwrap();
        let current_pos = char_order.iter().position(|&c| c == current_char).unwrap();

        // When the target position is less than or equal to the current position, we need to loop back
        // around
        if target_pos <= current_pos {
            total += 6-current_pos+target_pos;
        } else {
            // Otherwise simply find the difference between the two
            total += target_pos - current_pos;
        }
        // Update current position
        current_char = i;
    }

    // Print the output, which in this case is the total distance traveled
    println!("{}", total);

}

