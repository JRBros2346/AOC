fn main() {
    let input = include_str!("input/day03.txt")
        .trim()
        .lines()
        .map(|l| {
            l.trim()
                .chars()
                .map(|c| {
                    if c == '#' {
                        true
                    } else if c == '.' {
                        false
                    } else {
                        unreachable!()
                    }
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let rows = input.len() as isize;
    let cols = input[0].len() as isize;
    let mut squares = 0;
    for i in 0..rows {
        for j in 0..cols {
            if input[i as usize][j as usize] {
                for x in 1..(rows - i).min(cols - j) {
                    if input[(i + x) as usize][j as usize]
                        && input[i as usize][(j + x) as usize]
                        && input[(i + x) as usize][(j + x) as usize]
                    {
                        squares += 1;
                    }
                }
            }
        }
    }
    println!("{squares}");
    squares = 0;
    let mut find = |ax: isize, ay: isize, bx: isize, by: isize| {
        let mx = ax + bx;
        let my = ay + by;
        let dx = ay - by;
        let dy = bx - ax;
        let mut px = mx + dx;
        let mut py = my + dy;
        let mut qx = mx - dx;
        let mut qy = my - dy;
        if px % 2 != 0 || py % 2 != 0 || qx % 2 != 0 || qy % 2 != 0 {
            return;
        }
        px /= 2;
        py /= 2;
        qx /= 2;
        qy /= 2;
        if (0..rows).contains(&px)
            && (0..cols).contains(&py)
            && (0..rows).contains(&qx)
            && (0..cols).contains(&qy)
            && input[px as usize][py as usize]
            && input[qx as usize][qy as usize]
        {
            squares += 1;
        }
    };
    for i in 0..rows {
        for j in 0..cols {
            if input[i as usize][j as usize] {
                for y in j + 1..cols {
                    if input[i as usize][y as usize] {
                        find(i, j, i, y);
                    }
                }
                for x in i + 1..rows {
                    for y in 0..cols {
                        if input[x as usize][y as usize] {
                            find(i, j, x, y);
                        }
                    }
                }
            }
        }
    }
    println!("{}", squares / 2);
}
