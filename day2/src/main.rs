use std::fs::read_to_string;

fn main() {
    let string = read_to_string("data.txt").unwrap();
    let input = get_input(&string);
    part1(input.clone());
    part1(rearange_program(input));
}

fn part1(input: Vec<char>) {
    dbg!(&input);
    let mut pos = 0;

    let mut found = true;
    for command in input {
        while get_waypoint(pos) != command || found {
            pos += 1;
            found = false;
        }
        found = true;
    }
    dbg!(pos);
}

fn get_waypoint(pos: u32) -> char {
    match pos % 6 {
        0 => 'r',
        1 => 'o',
        2 => 'y',
        3 => 'g',
        4 => 'b',
        5 => 'v',
        _ => panic!(),
    }
}

fn rearange_program(program: Vec<char>) -> Vec<char> {
    let order = ['r', 'v', 'b', 'g', 'y', 'o'];

    order
        .iter()
        .flat_map(|&c| std::iter::repeat_n(c, program.iter().filter(|&&x| x == c).count()))
        .collect()
}

fn get_input(string: &str) -> Vec<char> {
    string.trim().chars().collect()
}
