

mod day01;

fn main() {
    let day = "day01";
    let input = read_input(day);
    let parsed_input = day01::parse(&input);
    let result = day01::part1(&parsed_input);
    println!("{}", result);
    let result2 = day01::part2(&parsed_input);
    println!("{}", result2);
}

fn read_input(day: &str) -> String {
    use std::io::{Read};
    // Read selected input file from the top level input folder
    let mut input = String::new();
    let path = format!("inputs/{}.txt", day);
    let mut file = std::fs::File::open(path).unwrap();
    file.read_to_string(&mut input).unwrap();
    input
}
