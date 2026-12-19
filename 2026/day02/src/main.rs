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
        if index < &color_indexes[&lowest_waypoint] && color_counts[color] > 0 {
            lowest_waypoint = *color;
        }
    }
    return lowest_waypoint;
}

/// gets the waypoint with the provided distance away from the current waypoint based
/// on provided color indexes
fn get_waypoint_given_distance_from_loc(loc: &char, dist: &usize, color_indexes: &HashMap<char, usize>) -> char {
    let index_at_dist: usize = (color_indexes[loc] + dist) % color_indexes.len();
    for (color, index) in color_indexes {
        if *index == index_at_dist {
            return *color;
        }
    }
    // fallback
    return 'r';
}

/// gets next best waypoint available i.e. one with biggest distance from the current
/// loc and still has count > 0
fn get_next_best_available_waypoint(loc: &char, color_counts: &HashMap<char, usize>, color_indexes: &HashMap<char, usize>) -> (char, usize) {
    let mut next_best: usize = 6;
    while next_best > 0 {
        let next_best_color: char = get_waypoint_given_distance_from_loc(&loc, &next_best, &color_indexes);
        if color_counts[&next_best_color] > 0 {
            return (next_best_color, next_best);
        }
        next_best -= 1;
    }
    // fallback
    return (*loc, next_best);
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

        let mut remaining_waypoints: usize = waypoints.len() - 1;
        // Set loc to the "lowest" waypoint found
        let mut loc: char = 'r';
        // Initialize distance to cost of getting from r to the first waypoint
        let (temp_color, mut distance) = get_next_best_available_waypoint(&loc, &color_counts, &color_indexes);
        loc = temp_color;
        // Decrement the found lowest waypoints color count
        *color_counts.entry(loc).or_insert(0) -= 1;

        while remaining_waypoints > 0 {
            // get next best available waypoint, update distance and loc with it
            let (waypoint_color, waypoint_dist) = get_next_best_available_waypoint(&loc, &color_counts, &color_indexes);
            //println!("going from {} to {} for dist {}", loc, waypoint_color, waypoint_dist);
            loc = waypoint_color;
            distance += waypoint_dist;
            remaining_waypoints -= 1;
            *color_counts.entry(loc).or_insert(0) -= 1;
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
    //for &file in &["test.txt"] {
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
