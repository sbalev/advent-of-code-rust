pub const TITLE: &str = "Rhythmic Factory";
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
    let mut seen = [false; 10000];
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

/// Same results as `solve_input`, faster.
///
/// Each push is done in two passes:
/// 1. For each button, apply it to the whole frontier (the values found by
///    the previous push). The `match` on the button is outside the loop, and
///    the operations are branchless (no loops over digits, no division by a
///    runtime divisor), so the compiler vectorizes these loops.
/// 2. Insert the candidates into `values`. Every candidate is written, but
///    `len` only grows if it's new: no branch, so no branch mispredictions
///    on the unpredictable "seen / not seen" outcome.
pub fn solve_input_claude(input: &str) -> (u32, u32) {
    let buttons: Vec<Button> = input
        .split_ascii_whitespace()
        .map(|s| Button::parse(s.as_bytes()))
        .collect();
    // `& (SIZE - 1)` on the indices lets the compiler remove the bounds checks
    let mut seen = [false; SIZE];
    let mut values = [0; SIZE];
    let mut candidates = Vec::with_capacity(buttons.len() * MAX);
    seen[0] = true;
    let (mut start, mut len, mut sum) = (0, 1, 0);
    let (mut pushes, mut part1) = (0, 0);
    while start < len {
        let frontier = &values[start..len];
        candidates.clear();
        for b in &buttons {
            match *b {
                Button::Append(a) => apply(&mut candidates, frontier, |n| 10 * n + a),
                Button::Mult(a) => apply(&mut candidates, frontier, |n| n * a),
                Button::Div(a) => {
                    // n / a == (n * m) >> 17 for every n <= 9999 and a <= 9
                    let m = (1u32 << 17).div_ceil(a);
                    apply(&mut candidates, frontier, |n| (n * m) >> 17)
                }
                Button::Replace(from, to) => {
                    apply(&mut candidates, frontier, |n| replace_fast(n, from, to))
                }
                Button::Oct => apply(&mut candidates, frontier, octal_fast),
                Button::Bksp => apply(&mut candidates, frontier, |n| n / 10),
            }
        }
        start = len;
        for &next in &candidates {
            let i = next as usize & (SIZE - 1);
            let new = !seen[i];
            seen[i] = true;
            values[len & (SIZE - 1)] = next;
            len += usize::from(new);
            sum += next * u32::from(new);
        }
        pushes += 1;
        if pushes <= 3 {
            part1 = sum;
        }
    }
    (part1, sum)
}

const MAX: usize = 10000;
const SIZE: usize = 1 << 14; // power of two > MAX

/// Pushes the button `f` on every value of `frontier`.
fn apply(out: &mut Vec<u32>, frontier: &[u32], f: impl Fn(u32) -> u32) {
    out.extend(frontier.iter().map(|&n| {
        let r = f(n);
        if r < MAX as u32 {
            r
        } else {
            n
        }
    }));
}

/// Branchless `replace_digit` for `n <= 9999`.
fn replace_fast(n: u32, from: u32, to: u32) -> u32 {
    let digits = [n % 10, n / 10 % 10, n / 100 % 10, n / 1000];
    let pows = [1, 10, 100, 1000];
    // sum of the powers of 10 where a (non leading zero) digit equals `from`
    let mut mask = 0;
    for i in 0..4 {
        let real = i == 0 || n >= pows[i];
        mask += pows[i] * u32::from(real && digits[i] == from);
    }
    // n + (to - from) * mask, `to - from` may be negative
    n.wrapping_add(to.wrapping_sub(from).wrapping_mul(mask))
}

/// Branchless `octal` for `n < 8^5`.
fn octal_fast(n: u32) -> u32 {
    (n & 7) + (n >> 3 & 7) * 10 + (n >> 6 & 7) * 100 + (n >> 9 & 7) * 1000 + (n >> 12 & 7) * 10000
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

    #[test]
    fn test_claude() {
        for n in 0..10000 {
            assert_eq!(octal(n), octal_fast(n), "oct {n}");
            for a in 1..10 {
                assert_eq!(n / a, (n * (1u32 << 17).div_ceil(a)) >> 17, "{n} / {a}");
            }
            for from in 0..10 {
                for to in 0..10 {
                    let expected = replace_digit(n, from, to);
                    assert_eq!(expected, replace_fast(n, from, to), "{n} {from}->{to}");
                }
            }
        }
        for input in [
            "[9] [*9] [/2] [1->9] [oct] [bksp]",
            "[0->5]",
            "[bksp]",
            "[5] [1->0] [0->7] [/3] [*8]",
            INPUT,
        ] {
            assert_eq!(solve_input(input), solve_input_claude(input), "{input}");
        }
    }

    #[test]
    #[ignore] // timing only, see crate::util::timing
    fn timing() {
        crate::util::timing::compare("2026 day 05", INPUT, solve_input, solve_input_claude);
    }
}
