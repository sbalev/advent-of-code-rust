const INPUT: &str = include_str!("../../data/year2026/day04/input.txt");

pub fn solve() -> (usize, usize) {
    solve_input(INPUT)
}

pub fn solve_input(input: &str) -> (usize, usize) {
    let mut pattern = vec![b'?'; input.len()];
    let part1 = input
        .lines()
        .map(|l| min_len(l.as_bytes(), &mut pattern))
        .sum();
    let all: String = input.lines().collect();
    let part2 = min_len(all.as_bytes(), &mut pattern);
    (part1, part2)
}

fn min_len(colors: &[u8], pattern: &mut [u8]) -> usize {
    for len in 1..colors.len() {
        if can_match(colors, &mut pattern[0..len]) {
            return len;
        }
    }
    colors.len()
}

fn can_match(colors: &[u8], pattern: &mut [u8]) -> bool {
    pattern.fill(b'?');
    for (i, &c) in colors.iter().enumerate().filter(|(_, &c)| c != b'?') {
        let j = i % pattern.len();
        if pattern[j] == b'?' {
            pattern[j] = c;
        } else if pattern[j] != c {
            return false;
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
        let mut pattern = vec![b'?'; example.len()];
        assert_eq!(
            example
                .lines()
                .map(|l| min_len(l.as_bytes(), &mut pattern))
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
