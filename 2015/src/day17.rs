fn main() {
    let input = include_str!("input/day17.txt")
        .trim()
        .lines()
        .map(|v| v.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    let mut volumes = vec![0; 151];
    volumes[0] = 1;
    for &container in &input {
        for j in (container..=150).rev() {
            volumes[j] += volumes[j - container];
        }
    }
    println!("{}", volumes[150]);
    let mut min_ways = vec![(usize::MAX, 0); 151];
    min_ways[0].0 = 0;
    min_ways[0].1 = 1;
    for &container in &input {
        for j in (container..=150).rev() {
            if min_ways[j - container].0 == usize::MAX {
                continue;
            }
            let candidate = min_ways[j - container].0 + 1;
            if candidate < min_ways[j].0 {
                min_ways[j].0 = candidate;
                min_ways[j].1 = min_ways[j - container].1;
            } else if candidate == min_ways[j].0 {
                min_ways[j].1 += min_ways[j - container].1;
            }
        }
    }
    println!("{}", min_ways[150].1);
}
