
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
    let (n, x): (usize, u64) = (sc.next(), sc.next());
    let a: Vec<u64> = sc.vec(n);

    let mut result = String::with_capacity(n);
    let mut prev_num = 0u64;

    for num in a {
        let candidate = [
            ('-', num),
            ('+', num + x),
            ('*', num * x),
        ]
        .into_iter()
        .filter(|&(_, val)| val >= prev_num)
        .min_by_key(|&(_, val)| val);

        match candidate {
            Some((sign, val)) => {
                result.push(sign);
                prev_num = val;
            }
            None => {
                result = "-1".to_string();
                break;
            }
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
