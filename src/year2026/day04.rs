const INPUT: &str = include_str!("../../data/year2026/day04/input.txt");

pub fn solve() -> (usize, usize) {
    solve_input(INPUT)
}

pub fn solve_input(input: &str) -> (usize, usize) {
    let part1 = input.lines().map(|l| min_len(l.as_bytes())).sum();
    let all: String = input.lines().collect();
    let part2 = min_len(all.as_bytes());
    (part1, part2)
}

fn min_len(seq: &[u8]) -> usize {
    (1..seq.len() + 1).position(|l| can_match(seq, l)).unwrap() + 1
}

fn can_match(seq: &[u8], len: usize) -> bool {
    for start in 0..len {
        let mut target = b'?';
        for &c in seq[start..].iter().step_by(len).filter(|&&x| x != b'?') {
            if target == b'?' {
                target = c;
            } else if c != target {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let example = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";
        assert_eq!(
            example
                .lines()
                .map(|l| min_len(l.as_bytes()))
                .collect::<Vec<_>>(),
            vec![3, 2, 5, 4, 1, 1]
        );
        assert_eq!(solve_input(example).0, 16);
    }

    #[test]
    fn test_part2() {
        let example = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(solve_input(example).1, 16);
    }
}
