// seq_length = 1
// while !can_print_sequence(barcode, seq_length) { seq_length += 1 }
// then just print seq_length
//
// can_print_sequence just needs to iterate over barcode seq_length at a time and keep track
// of what char is used for each slot in seq_length, ? don't count, if there is ever a
// conflict between char found and char already used at that slot then return false, else
// if make it through entire sequence then return true!

fn can_print_sequence(barcode: &Vec<char>, seq_length: usize) -> bool {
    let mut slots: Vec<char> = vec![' '; seq_length];

    for (index, digit) in barcode.iter().enumerate() {
        // calculate position in current iteration of sequence
        let pos: usize = index % seq_length;
        // fill slot if the current item is not a question mark and slot is empty
        // if there is already an item in slot and it doesn't match then can't use
        // a sequence this short!
        if *digit == '?' {
            continue;
        }
        if slots[pos] == ' ' {
            slots[pos] = *digit;
        }
        if slots[pos] != *digit {
            return false;
        }
    }
    return true;
}

fn print_min_sequence_lengths_total(input: &String) {
    let mut total: usize = 0;
    for line in input.lines() {
        let barcode: Vec<char> = line.chars().collect();
        let mut seq_length: usize = 1;
        while !can_print_sequence(&barcode, seq_length) {
            seq_length += 1;
        }
        //println!("{}", seq_length);
        total += seq_length;
    }
    println!("Total: {}", total);
}

fn print_giant_barcode_min_sequence_length(input: &String) {
    let mut barcode: Vec<char> = vec![];
    for line in input.lines() {
        barcode.append(&mut line.chars().collect());
    }
    //let s: String = barcode.iter().collect();
    //println!("{}", s);
    let mut seq_length: usize = 1;
    while !can_print_sequence(&barcode, seq_length) {
        seq_length += 1;
    }
    println!("Length: {}", seq_length);
}

fn main() {
    for &file in &["test1.txt", "test2.txt", "input.txt"] {
        let input = std::fs::read_to_string(format!("day04/{}", file))
            .expect(&format!("Failed to read file: {}", file))
            .trim_end()
            .to_string();

        println!("Part 1: {}:", file);
        print_min_sequence_lengths_total(&input);
        println!("Part 2: {}:", file);
        print_giant_barcode_min_sequence_length(&input);
    }
}
