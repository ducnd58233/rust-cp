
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
    use std::collections::HashMap;

    let n: usize = sc.next();
    let a: Vec<usize> = sc.vec(n);

    let mut map = HashMap::new();

    for (i, &num) in a.iter().enumerate() {
        map.insert(num, i);
    }

    let mut result = 0usize;
    let mut curr_idx = 0usize;

    for i in (1..=n).rev() {
        if let Some(&idx) = map.get(&i) {
            result += curr_idx.abs_diff(idx);
            curr_idx = idx;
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
