use std::{collections::HashMap, process::exit};

fn main() {
    let input =
        include_str!("input/day06.txt")
            .trim()
            .lines()
            .fold(HashMap::new(), |mut acc, l| {
                let (a, rest) = l.split_once('-').unwrap();
                let a = a.parse::<usize>().unwrap();
                for b in rest.split(',') {
                    let b = b.parse::<usize>().unwrap();
                    acc.entry(a).or_insert(Vec::with_capacity(4)).push(b);
                    acc.entry(b).or_insert(Vec::with_capacity(4)).push(a);
                }
                acc
            });
    let corners = input
        .iter()
        .filter_map(|(l, h)| if h.len() == 2 { Some(l) } else { None })
        .copied()
        .collect::<Vec<_>>();
    let mut edge1 = vec![corners[0], input[&corners[0]][0]];
    let mut edge2 = vec![corners[0], input[&corners[0]][1]];
    while input[edge1.last().unwrap()].len() == 3 {
        let prev = edge1.iter().rev().nth(1).unwrap();
        let [next] = input[edge1.last().unwrap()]
            .iter()
            .filter(|&v| input[v].len() < 4 && v != prev)
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        edge1.push(*next);
    }
    while input[edge2.last().unwrap()].len() == 3 {
        let prev = edge2.iter().rev().nth(1).unwrap();
        let [next] = input[edge2.last().unwrap()]
            .iter()
            .filter(|&v| input[v].len() < 4 && v != prev)
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        edge2.push(*next);
    }
    assert_eq!(edge1.len() % 2, 1);
    assert_eq!(edge2.len() % 2, 1);
    let mut grid = vec![vec![0; edge1.len()]; edge2.len()];
    grid[0] = edge1;
    for (i, &l) in edge2.iter().enumerate() {
        grid[i][0] = l;
    }
    for i in 1..grid.len() {
        for j in 1..grid[0].len() {
            let [l] = input[&grid[i - 1][j]]
                .iter()
                .copied()
                .filter(|l| input[&grid[i][j - 1]].contains(l) && l != &grid[i - 1][j - 1])
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            grid[i][j] = l;
        }
    }
    println!("{}", grid[grid.len() / 2][grid[0].len() / 2]);

    for _ in 0..2 {
        for _ in 0..4 {
            let one = pos(&grid, 1);
            let off = [47 - one[0], 30 - one[1]];
            let two = pos(&grid, 2);
            let three = pos(&grid, 3);
            if [two[0] + off[0], two[1] + off[1]] == [29, 59]
                && [three[0] + off[0], three[1] + off[1]] == [56, 35]
            {
                let [x, y] = pos(&grid, 2026);
                println!("{},{}", x + off[0], y + off[1]);
                exit(0);
            }

            grid = rotate(&grid);
        }
        grid = flip(&grid);
    }
    unreachable!()
}

fn rotate(grid: &[Vec<usize>]) -> Vec<Vec<usize>> {
    (0..grid[0].len())
        .map(|c| (0..grid.len()).rev().map(|r| grid[r][c]).collect())
        .collect()
}

fn flip(grid: &[Vec<usize>]) -> Vec<Vec<usize>> {
    grid.iter()
        .map(|r| r.iter().rev().copied().collect())
        .collect()
}

fn pos(grid: &[Vec<usize>], l: usize) -> [isize; 2] {
    let (i, r) = grid
        .iter()
        .enumerate()
        .find(|(_, r)| r.contains(&l))
        .unwrap();
    let j = r.iter().position(|&e| e == l).unwrap();
    [i as isize, j as isize]
}
