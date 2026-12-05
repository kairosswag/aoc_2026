use day05::run;
use std::io::{self, Write};

fn main() {
    let mut out = io::stdout().lock();
    out.write_all(b"go\n").unwrap();
    out.flush().unwrap();

    let (p1, p2) = run(io::stdin().lock());
    writeln!(out, "{p1}\n{p2}").unwrap();
}

#[cfg(test)]
mod tests_day05 {
    use day05::run;

    #[test]
    fn example() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!((4268, 35332647), run(input.as_bytes()));
    }
}
