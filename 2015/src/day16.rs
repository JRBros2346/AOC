fn main() {
    let input = include_str!("input/day16.txt")
        .trim()
        .lines()
        .enumerate()
        .map(|(i, l)| {
            let (aunt, rest) = l.split_once(": ").unwrap();
            if let ("Sue", n) = aunt.split_once(' ').unwrap() {
                assert_eq!(n, format!("{}", i + 1));
            } else {
                unreachable!()
            }
            let mut remembrance = Remembrance::default();
            for memory in rest.split(", ") {
                let (key, value) = memory.split_once(": ").unwrap();
                *(match key {
                    "children" => &mut remembrance.children,
                    "cats" => &mut remembrance.cats,
                    "samoyeds" => &mut remembrance.samoyeds,
                    "pomeranians" => &mut remembrance.pomeranians,
                    "akitas" => &mut remembrance.akitas,
                    "vizslas" => &mut remembrance.vizslas,
                    "goldfish" => &mut remembrance.goldfish,
                    "trees" => &mut remembrance.trees,
                    "cars" => &mut remembrance.cars,
                    "perfumes" => &mut remembrance.perfumes,
                    _ => unreachable!(),
                }) = Some(value.parse().unwrap());
            }
            remembrance
        })
        .collect::<Vec<_>>();

    let mut candidates = input.iter().enumerate().filter_map(|(i, a)| {
        if a.children.is_none_or(|v| v == 3)
            && a.cats.is_none_or(|v| v == 7)
            && a.samoyeds.is_none_or(|v| v == 2)
            && a.pomeranians.is_none_or(|v| v == 3)
            && a.akitas.is_none_or(|v| v == 0)
            && a.vizslas.is_none_or(|v| v == 0)
            && a.goldfish.is_none_or(|v| v == 5)
            && a.trees.is_none_or(|v| v == 3)
            && a.cars.is_none_or(|v| v == 2)
            && a.perfumes.is_none_or(|v| v == 1)
        {
            Some(i + 1)
        } else {
            None
        }
    });
    println!("{:?}", candidates.next().unwrap());
    assert!(candidates.next().is_none());

    let mut candidates = input.iter().enumerate().filter_map(|(i, a)| {
        if a.children.is_none_or(|v| v == 3)
            && a.cats.is_none_or(|v| v > 7)
            && a.samoyeds.is_none_or(|v| v == 2)
            && a.pomeranians.is_none_or(|v| v < 3)
            && a.akitas.is_none_or(|v| v == 0)
            && a.vizslas.is_none_or(|v| v == 0)
            && a.goldfish.is_none_or(|v| v < 5)
            && a.trees.is_none_or(|v| v > 3)
            && a.cars.is_none_or(|v| v == 2)
            && a.perfumes.is_none_or(|v| v == 1)
        {
            Some(i + 1)
        } else {
            None
        }
    });
    println!("{:?}", candidates.next().unwrap());
    assert!(candidates.next().is_none());
}

#[derive(Default)]
struct Remembrance {
    children: Option<usize>,
    cats: Option<usize>,
    samoyeds: Option<usize>,
    pomeranians: Option<usize>,
    akitas: Option<usize>,
    vizslas: Option<usize>,
    goldfish: Option<usize>,
    trees: Option<usize>,
    cars: Option<usize>,
    perfumes: Option<usize>,
}
