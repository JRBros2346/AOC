fn main() {
    let mut input: [[bool; 100]; 100] = include_str!("input/day18.txt")
        .trim()
        .lines()
        .map(|l| {
            l.chars()
                .map(|c| match c {
                    '#' => true,
                    '.' => false,
                    _ => unreachable!(),
                })
                .collect::<Vec<_>>()
                .try_into()
                .unwrap()
        })
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();

    let mut back = input;
    let mut front = input;
    for _ in 0..100 {
        for i in 0..100 {
            for j in 0..100 {
                let count = neigh(i, j)
                    .into_iter()
                    .map(|[x, y]| back[x][y])
                    .filter(|&b| b)
                    .count();
                front[i][j] = count == 3 || (back[i][j] && count == 2);
            }
        }
        back = front;
    }
    println!(
        "{}",
        front
            .map(|r| r.iter().filter(|&&b| b).count())
            .iter()
            .sum::<usize>()
    );

    input[0][0] = true;
    input[0][99] = true;
    input[99][0] = true;
    input[99][99] = true;
    back = input;
    front = input;
    for _ in 0..100 {
        for i in 0..100 {
            for j in 0..100 {
                let count = neigh(i, j)
                    .into_iter()
                    .map(|[x, y]| back[x][y])
                    .filter(|&b| b)
                    .count();
                front[i][j] = count == 3 || (back[i][j] && count == 2);
            }
        }
        front[0][0] = true;
        front[0][99] = true;
        front[99][0] = true;
        front[99][99] = true;
        back = front;
    }
    println!(
        "{}",
        front
            .map(|r| r.iter().filter(|&&b| b).count())
            .iter()
            .sum::<usize>()
    );
}

fn neigh(x: usize, y: usize) -> Vec<[usize; 2]> {
    let mut output = Vec::with_capacity(8);
    if x > 0 {
        output.push([x - 1, y]);
    }
    if x < 99 {
        output.push([x + 1, y]);
    }
    if y > 0 {
        output.push([x, y - 1]);
    }
    if y < 99 {
        output.push([x, y + 1]);
    }
    if x > 0 && y > 0 {
        output.push([x - 1, y - 1]);
    }
    if x > 0 && y < 99 {
        output.push([x - 1, y + 1]);
    }
    if x < 99 && y > 0 {
        output.push([x + 1, y - 1]);
    }
    if x < 99 && y < 99 {
        output.push([x + 1, y + 1]);
    }
    output
}
