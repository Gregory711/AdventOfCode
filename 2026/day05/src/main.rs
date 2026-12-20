use std::collections::HashSet;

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

fn press_button(screen: &usize, button: &String) -> usize {
    let button_chars: Vec<char> = button.chars().collect();
    if button_chars[0] == '*' {
        let a: usize = button.strip_prefix('*').unwrap().parse().unwrap();
        return screen * a;
    } else if button_chars[0] == '/' {
        let a: usize = button.strip_prefix('/').unwrap().parse().unwrap();
        return screen / a;
    } else if button_chars.len() > 1 && button_chars[1] == '-' {
        return screen.to_string().replace(button_chars[0], &button_chars[3].to_string()).parse().unwrap();
    } else if button_chars[0] == 'o' {
        let oct_string: String = format!("{:o}", screen);
        return oct_string.parse().unwrap();
    } else if button_chars[0] == 'b' {
        if *screen <= 9 {
            return 0;
        }
        let mut new_screen: String = screen.to_string();
        new_screen.pop();
        return new_screen.parse().unwrap();
    } else {
        if *screen == 0 {
            return button.parse().unwrap();
        }
        let screen_string: String = screen.to_string();
        return format!("{screen_string}{button}").parse().unwrap();
    }
}

fn print_button_press_results_sum(input: &String) {
    let button_strings: Vec<String> = extract_button_strings(&input);
    let mut screens: HashSet<usize> = HashSet::new();
    screens.insert(0);

    for _ in 0..3 {
        let mut newScreens: Vec<usize> = vec![];
        for screen in &screens {
            for button_string in &button_strings {
                newScreens.push(press_button(&screen, &button_string));
            }
        }
        screens.extend(newScreens);
    }

    let mut sum: usize = 0;
    for screen in screens {
        sum += screen;
    }
    println!("Sum: {}", sum);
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
