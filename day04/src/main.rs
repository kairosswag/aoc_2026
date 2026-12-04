use day04::run;
use std::io::{self, Write};

fn main() {
    let mut out = io::stdout().lock();
    out.write_all(b"go\n").unwrap();
    out.flush().unwrap();

    let (p1, p2) = run(io::stdin().lock());
    writeln!(out, "{p1}\n{p2}").unwrap();
}

#[cfg(test)]
mod tests_day04 {
    use day04::run;

    #[test]
    fn example() {
        let input = "rro??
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
        assert_eq!((31, 16), run(input.as_bytes()));
    }
}
