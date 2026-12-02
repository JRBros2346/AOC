use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

fn main() {
    let mut input = include_str!("input/day01.txt")
        .lines()
        .map(str::parse::<usize>)
        .fold(HashMap::new(), |mut acc, i| {
            let i = i.unwrap();
            *acc.entry(i).or_insert(0usize) += 1;
            acc
        })
        .into_iter()
        .map(|(i, c)| (c, i))
        .collect::<BinaryHeap<_>>();
    let (_, a) = input.pop().unwrap();
    let (_, b) = input.pop().unwrap();
    let (_, c) = input.pop().unwrap();
    println!("{}", a * b * c);
    let mut input = input.into_iter().map(Reverse).collect::<BinaryHeap<_>>();
    let Reverse((_, a)) = input.pop().unwrap();
    let Reverse((_, b)) = input.pop().unwrap();
    let Reverse((_, c)) = input.pop().unwrap();
    println!("{}", a * b * c);
}
