use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
};

fn main() {
    let mut input = include_str!("input/day19.txt").lines();
    let molecule = decompose(input.next_back().unwrap());
    input.next_back();
    let reactions = input.fold(HashMap::new(), |mut acc, l| {
        let (k, v) = l.split_once(" => ").unwrap();
        acc.entry(k.to_string())
            .or_insert(vec![])
            .push(decompose(v));
        acc
    });
    let react = |mol: &Vec<String>| {
        let mut set = HashSet::new();
        for (i, atom) in mol.iter().enumerate() {
            for r in reactions.get(atom).unwrap_or(&vec![]) {
                let mut new = Vec::new();
                new.extend_from_slice(&mol[..i]);
                new.extend_from_slice(r);
                new.extend_from_slice(&mol[i + 1..]);
                set.insert(new);
            }
        }
        set
    };
    println!("{}", react(&molecule).len());
    let mut unreact = reactions
        .iter()
        .flat_map(|(k, vs)| vs.iter().map(|v| (v.as_slice(), k.as_str())))
        .collect::<Vec<_>>();
    unreact.sort_unstable_by_key(|(k, _)| Reverse(k.len()));
    println!(
        "{}",
        solve(molecule, &unreact, &mut HashSet::new()).unwrap()
    );
}

fn solve(
    mol: Vec<String>,
    unreact: &[(&[String], &str)],
    dead: &mut HashSet<Vec<String>>,
) -> Option<usize> {
    if mol == vec!["e"] {
        return Some(0);
    }
    if mol.iter().any(|a| a == "e") || dead.contains(&mol) {
        return None;
    }
    for (from, to) in unreact {
        if from.len() > mol.len() {
            continue;
        }
        for i in 0..=mol.len() - from.len() {
            if mol[i..i + from.len()] == **from {
                let mut new = mol[..i].to_vec();
                new.push(to.to_string());
                new.extend_from_slice(&mol[i + from.len()..]);
                if let Some(n) = solve(new, unreact, dead) {
                    return Some(n + 1);
                }
            }
        }
    }
    dead.insert(mol);
    None
}

fn decompose(molecule: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    for c in molecule.chars() {
        if c.is_uppercase() {
            if !cur.is_empty() {
                out.push(cur);
            }
            cur = c.to_string();
        } else {
            cur.push(c);
        }
    }
    out.push(cur);
    out
}
