use std::collections::HashMap;

fn waypoint_distance(start: &char, end: &char, indexes: &HashMap<char, usize>) -> usize {
    if indexes[end] > indexes[start] {
        return indexes[end] - indexes[start];
    }
    // (cost of cycling) plus cost to get from beginning of sequence to the end char
    return (6 - indexes[start]) + indexes[end]
}

fn print_distances(programs: &String) {
    let mut color_indexes: HashMap<char, usize> = HashMap::new();
    color_indexes.insert('r', 0);
    color_indexes.insert('o', 1);
    color_indexes.insert('y', 2);
    color_indexes.insert('g', 3);
    color_indexes.insert('b', 4);
    color_indexes.insert('v', 5);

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

fn main() {
    for &file in &["test.txt", "input.txt"] {
        let input = std::fs::read_to_string(format!("day02/{}", file))
            .expect(&format!("Failed to read file: {}", file))
            .trim_end()
            .to_string();

        println!("Part 1: {}:", file);
        print_distances(&input);
    }
}
