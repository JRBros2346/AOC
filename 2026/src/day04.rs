fn main() {
    let input = include_str!("input/day04.txt")
        .trim()
        .lines()
        .collect::<Vec<_>>();
    let mut count = 0;
    for barcode in &input {
        count += find_count(barcode.as_bytes());
    }
    println!("{count}");
    let input = input.join("");
    println!("{}", find_count(input.as_bytes()))
}

fn find_count(barcode: &[u8]) -> usize {
    for i in 1..barcode.len() {
        let hypothesis = Hypothesis::init(i);
        if hypothesis.test(barcode) {
            return i;
        }
    }
    barcode.len()
}

struct Hypothesis(Vec<u8>);
impl Hypothesis {
    fn init(len: usize) -> Self {
        Self(vec![b'?'; len])
    }
    fn test(mut self, sample: &[u8]) -> bool {
        for chunk in sample.chunks(self.0.len()) {
            for (j, &c) in chunk.iter().enumerate() {
                if self.0[j] == b'?' {
                    self.0[j] = c
                } else if c != b'?' && self.0[j] != c {
                    return false;
                }
            }
        }
        true
    }
}
