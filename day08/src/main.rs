use day08::run;
use std::io::{self, Write};

fn main() {
    let mut out = io::stdout().lock();
    out.write_all(b"go\n").unwrap();
    out.flush().unwrap();

    let (p1, p2) = run(io::stdin().lock());
    writeln!(out, "{p1}\n{p2}").unwrap();
}

#[cfg(test)]
mod tests_day08 {
    use day08::run;

    #[test]
    fn example() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        assert_eq!(("dceacbed".to_string(), "edebcaac".to_string()), run(input.as_bytes()));
    }
}
