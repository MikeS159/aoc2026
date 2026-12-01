use std::collections::HashMap;

type Input = Vec<(u32, u32)>;

pub fn parse(input: &str) -> Input {
    let mut frequency = HashMap::with_capacity(2048);
    input
        .split_ascii_whitespace()
        .map(|token| token.parse::<u32>().unwrap())
        .for_each(|id| *frequency.entry(id).or_insert(0) += 1);

    let mut pairs: Vec<_> = frequency.into_iter().collect();
    // std HashMap iteration order is random per run, break count ties by id to stay deterministic
    pairs.sort_unstable_by_key(|&(id, count)| (count, id));
    pairs
}

pub fn part1(input: &Input) -> u32 {
    input.iter().rev().take(3).map(|(id, _)| id).product()
}

pub fn part2(input: &Input) -> u32 {
    input.iter().take(3).map(|(id, _)| id).product()
}