fn extract_button_strings(input: &String) -> Vec<String> {
    let mut raw_button_strings: Vec<&str> = input.split_whitespace().collect();
    let mut button_strings: Vec<String> = vec![];
    for raw_button_string in raw_button_strings {
        let mut button_string: &str = raw_button_string.trim().strip_prefix("[").unwrap().strip_suffix("]").unwrap();
        button_strings.push(button_string.to_string());
        //println!("Extracted button string: {}", button_string);
    }
    return button_strings;
}

fn print_button_press_results_sum(input: &String) {
    let button_strings: Vec<String> = extract_button_strings(&input);
}

fn main() {
    for &file in &["test1.txt", "input.txt"] {
        let input = std::fs::read_to_string(format!("day05/{}", file))
            .expect(&format!("Failed to read file: {}", file))
            .trim_end()
            .to_string();

        println!("Part 1: {}:", file);
        print_button_press_results_sum(&input);
    }
}
