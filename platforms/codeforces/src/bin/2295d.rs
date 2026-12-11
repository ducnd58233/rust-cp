
use std::io::{self, Read, Write};
use std::str::{FromStr, SplitWhitespace};

struct Scanner<'a> {
    tokens: SplitWhitespace<'a>,
}

#[allow(dead_code)]
impl<'a> Scanner<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            tokens: input.split_whitespace(),
        }
    }

    fn next<T: FromStr>(&mut self) -> T {
        self.tokens.next().unwrap().parse().ok().unwrap()
    }

    fn next_str(&mut self) -> &'a str {
        self.tokens.next().unwrap()
    }

    fn vec<T: FromStr>(&mut self, n: usize) -> Vec<T> {
        (0..n).map(|_| self.next()).collect()
    }
}

fn solve(sc: &mut Scanner<'_>, out: &mut impl Write) {
    let n: usize = sc.next();
    let s = sc.next_str().as_bytes();

    let mut result = 0u64;
    let mut count = 1u64;

    for i in 1..n {
        let (prev, curr) = (s[i - 1], s[i]);
        if prev == curr {
            count += 1;
        } else if matches!(
            (prev, curr),
            (b'L', b'R') | (b'R', b'L') | (b'U', b'D') | (b'D', b'U'),
        ) {
            result += count;
            count += 1;
        } else {
            count = 1;
        }
    }

    writeln!(out, "{}", result).unwrap();
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut sc = Scanner::new(&input);
    let mut out = io::BufWriter::new(io::stdout().lock());

    // Multiple test cases
    let t: usize = sc.next();

    for _ in 0..t {
        solve(&mut sc, &mut out);
    }

    // solve(&mut sc, &mut out);
}
