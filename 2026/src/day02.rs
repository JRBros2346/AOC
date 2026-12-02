fn main() {
    let mut input = include_str!("input/day02.txt")
        .trim()
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        })
        .collect::<Vec<_>>();
    let mut current = 0isize;
    let mut distance = 0;
    for &w in &input {
        let d = (w - current - 1).rem_euclid(6) + 1;
        distance += d;
        current += d;
        current %= 6;
    }
    println!("{distance}");
    input.sort_unstable_by_key(|w| -(w - 1).rem_euclid(6) - 1);
    current = 0isize;
    distance = 0;
    for &w in &input {
        let d = (w - current - 1).rem_euclid(6) + 1;
        distance += d;
        current += d;
        current %= 6;
    }
    println!("{distance}");
}
