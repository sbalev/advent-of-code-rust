const INPUT: &str = include_str!("../../data/year2026/day05/input.txt");

#[derive(Debug)]
enum Button {
    Append(u32),
    Mult(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

impl Button {
    fn parse(desc: &[u8]) -> Self {
        match desc[1] {
            b'*' => Self::Mult(digit(desc[2])),
            b'/' => Self::Div(digit(desc[2])),
            b'o' => Self::Oct,
            b'b' => Self::Bksp,
            _ => {
                if desc[2] == b'-' {
                    Self::Replace(digit(desc[1]), digit(desc[4]))
                } else {
                    Self::Append(digit(desc[1]))
                }
            }
        }
    }

    fn push(&self, current: u32) -> u32 {
        let result = match self {
            Self::Append(a) => 10 * current + a,
            Self::Mult(a) => current * a,
            Self::Div(a) => current / a,
            Self::Replace(a, b) => replace_digit(current, *a, *b),
            Self::Oct => octal(current),
            Self::Bksp => current / 10,
        };
        if result <= 9999 {
            result
        } else {
            current
        }
    }
}

pub fn solve() -> (u32, u32) {
    solve_input(INPUT)
}

pub fn solve_input(input: &str) -> (u32, u32) {
    let buttons = input
        .as_bytes()
        .split(|&c| c == b' ')
        .map(Button::parse)
        .collect::<Vec<_>>();
    // Keep the values in both a list (to iterate over them)
    // and in a "bitset" (to check if they were already seen in O(1))
    let mut values = Vec::with_capacity(10000);
    values.push(0);
    let mut seen = vec![false; 10000];
    seen[0] = true;
    let mut old_len = 0;
    let mut part1 = 0;
    for pushes in 1.. {
        let len = values.len();
        // iterate only on values obtained on the previous push
        for i in old_len..len {
            for b in &buttons {
                let next = b.push(values[i]) as usize;
                if !seen[next] {
                    seen[next] = true;
                    values.push(next as u32);
                }
            }
        }
        if pushes <= 3 {
            part1 = values.iter().sum();
        }
        if len == values.len() {
            break; // no new values
        }
        old_len = len;
    }
    (part1, values.iter().sum())
}

fn replace_digit(mut n: u32, from: u32, to: u32) -> u32 {
    let (mut result, mut base) = (0, 1);
    loop {
        let digit = n % 10;
        result += base * if digit == from { to } else { digit };
        n /= 10;
        if n == 0 {
            break result;
        }
        base *= 10;
    }
}

fn octal(mut n: u32) -> u32 {
    let (mut result, mut base) = (0, 1);
    while n > 0 {
        let digit = n & 7;
        result += base * digit;
        n >>= 3;
        base *= 10;
    }
    result
}

fn digit(c: u8) -> u32 {
    u32::from(c - b'0')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_buttons() {
        // Append
        let b = Button::parse(b"[3]");
        assert_eq!(b.push(0), 3);
        assert_eq!(b.push(b.push(0)), 33);

        // Mult
        let b = Button::parse(b"[*9]");
        assert_eq!(b.push(0), 0);
        assert_eq!(b.push(123), 123 * 9);

        // Div
        let b = Button::parse(b"[/7]");
        assert_eq!(b.push(118), 16);
        assert_eq!(b.push(b.push(118)), 2);

        // Replace
        assert_eq!(Button::parse(b"[1->8]").push(101), 808);
        assert_eq!(Button::parse(b"[0->8]").push(0), 8);

        // Oct
        let b = Button::parse(b"[oct]");
        assert_eq!(b.push(123), 173);
        assert_eq!(b.push(b.push(123)), 255);

        // Bksp
        let b = Button::parse(b"[bksp]");
        assert_eq!(b.push(26), 2);
        assert_eq!(b.push(b.push(26)), 0);
        assert_eq!(b.push(b.push(b.push(26))), 0);

        // overflow
        let b = Button::parse(b"[*2]");
        assert_eq!(b.push(4096), 8192);
        assert_eq!(b.push(b.push(4096)), 8192);
    }

    #[test]
    fn test_all() {
        let example = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(solve_input(example), (4268, 35332647));
        assert_eq!(solve_input("[0->5]"), (5, 5));
    }
}
