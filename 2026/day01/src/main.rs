use std::collections::HashMap;

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
struct IdStat {
    count: usize,
    id: usize
}

fn print_top_three_id_sum(input: &String) {
    let mut ids: HashMap<usize, usize> = HashMap::new();
    for line in input.lines() {
        *ids.entry(line.parse().unwrap()).or_insert(0) += 1;
    }

    let mut id_stats: Vec<IdStat> = vec!();
    for (id, count) in &ids {
        id_stats.push(IdStat{
            count: *count,
            id: *id
        });
    }
    id_stats.sort();

    println!("Smallest: {}", id_stats[0].id * id_stats[1].id * id_stats[2].id);
    id_stats.reverse();
    println!("Biggest: {}", id_stats[0].id * id_stats[1].id * id_stats[2].id);
}

fn main() {
    for &file in &["test.txt", "input.txt"] {
        let input = std::fs::read_to_string(format!("day01/{}", file))
            .expect(&format!("Failed to read file: {}", file))
            .trim_end()
            .to_string();

        println!("{}:", file);
        print_top_three_id_sum(&input);
    }
}
