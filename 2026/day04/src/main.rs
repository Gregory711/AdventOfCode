// seq_length = 1
// while !can_print_sequence(barcode, seq_length) { seq_length += 1 }
// then just print seq_length
//
// can_print_sequence just needs to iterate over barcode seq_length at a time and keep track
// of what char is used for each slot in seq_length, ? don't count, if there is ever a
// conflict between char found and char already used at that slot then return false, else
// if make it through entire sequence then return true!

fn print_min_sequence_length(input: &String) {
}

fn main() {
    for &file in &["test1.txt", "input.txt"] {
        let input = std::fs::read_to_string(format!("day04/{}", file))
            .expect(&format!("Failed to read file: {}", file))
            .trim_end()
            .to_string();

        println!("Part 1: {}:", file);
        print_min_sequence_length(&input);
    }
}
