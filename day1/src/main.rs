use std::{collections::HashMap, fs::read_to_string};

fn main() {
    let string = read_to_string("data.txt").unwrap();
    let input = get_input(&string);
    part1(input);
}

fn part1(input: Vec<i32>) {
    let mut map = HashMap::new();

    for line in input {
        map.entry(line).and_modify(|x| *x += 1).or_insert(1);
    }

    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_by_key(|x| x.1);
    entries.reverse();

    let answer = entries[0].0 * entries[1].0 * entries[2].0;
    dbg!(answer);

    entries.reverse();

    let answer = entries[0].0 * entries[1].0 * entries[2].0;
    dbg!(answer);
}

fn get_input(string: &str) -> Vec<i32> {
    string.lines().map(|x| x.parse().unwrap()).collect()
}
