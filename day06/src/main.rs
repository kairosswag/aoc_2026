use day06::run;
use std::io::{self, Write};

fn main() {
    let mut out = io::stdout().lock();
    out.write_all(b"go\n").unwrap();
    out.flush().unwrap();

    let (p1, p2) = run(io::stdin().lock());
    writeln!(out, "{p1}\n{p2}").unwrap();
}

#[cfg(test)]
mod tests_day06 {
    use day06::run;

    #[test]
    fn example() {
        let input = "<fillme>";
        assert_eq!((0, "hi".to_string()), run(input.as_bytes()));
    }
}
