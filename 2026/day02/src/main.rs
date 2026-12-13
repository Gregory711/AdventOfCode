use std::collections::HashMap;

fn waypoint_distance(start: &char, end: &char, indexes: &HashMap<char, usize>) -> usize {
    if indexes[end] > indexes[start] {
        return indexes[end] - indexes[start];
    }
    // (cost of cycling) plus cost to get from beginning of sequence to the end char
    return (6 - indexes[start]) + indexes[end]
}

fn print_distances(programs: &String, color_indexes: &HashMap<char, usize>) {
    for program in programs.lines() {
        let mut loc: char = 'r';
        let mut dist: usize = 0;
        let waypoints: Vec<char> = program.chars().collect();

        for waypoint in waypoints {
            dist += waypoint_distance(&loc, &waypoint, &color_indexes);
            loc = waypoint;
        }
        println!("{}", dist);
    }
}

/// returns the waypoint with the lowest index that has a nonzero count
fn get_lowest_waypoint(color_counts: &HashMap<char, usize>, color_indexes: &HashMap<char, usize>) -> char {
    let mut lowest_waypoint: char = 'v';
    for (color, index) in color_indexes {
        if index < &color_indexes[color] && color_counts[color] > 0 {
            lowest_waypoint = *color;
        }
    }
    return lowest_waypoint;
}

fn print_optimal_arrangements(programs: &String, color_indexes: &HashMap<char, usize>) {
    for program in programs.lines() {
        let mut color_counts: HashMap<char, usize> = HashMap::new();
        color_counts.insert('r', 0);
        color_counts.insert('o', 0);
        color_counts.insert('y', 0);
        color_counts.insert('g', 0);
        color_counts.insert('b', 0);
        color_counts.insert('v', 0);

        let waypoints: Vec<char> = program.chars().collect();

        for waypoint in &waypoints {
            *color_counts.entry(*waypoint).or_insert(0) += 1;
        }

        let mut distance: usize = 0;
        let mut remaining_waypoints: usize = waypoints.len() - 1;
        // Set loc to the "lowest" waypoint found
        let mut loc: char = get_lowest_waypoint(&color_counts, &color_indexes);
        // TODO: Decrement the found lowest waypoints color count

        while remaining_waypoints > 0 {
            // TODO: get next best available waypoint, update distance and loc with it
            remaining_waypoints -= 1;
        }

        println!("{}", distance);
    }
}

fn main() {
    let mut color_indexes: HashMap<char, usize> = HashMap::new();
    color_indexes.insert('r', 0);
    color_indexes.insert('o', 1);
    color_indexes.insert('y', 2);
    color_indexes.insert('g', 3);
    color_indexes.insert('b', 4);
    color_indexes.insert('v', 5);

    for &file in &["test.txt", "input.txt"] {
        let input = std::fs::read_to_string(format!("day02/{}", file))
            .expect(&format!("Failed to read file: {}", file))
            .trim_end()
            .to_string();

        println!("Part 1: {}:", file);
        print_distances(&input, &color_indexes);
        println!("Part 2: {}:", file);
        print_optimal_arrangements(&input, &color_indexes);
    }
}
