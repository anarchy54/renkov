//! Formats many scripts at once, for tools/verify.
//!
//! usage: batch INPUT OUTPUT [option=value]...   (scripts are separated by NUL)

use renkov_core::{format, Options};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut opts = Options::default();
    for a in &args[2..] {
        let (k, v) = a.split_once('=').expect("option=value");
        opts.set(k, v).unwrap();
    }
    let input = std::fs::read_to_string(&args[0]).unwrap();
    let (mut n, mut refused, mut unstable) = (0, 0, 0);
    let mut out = Vec::new();
    for sql in input.split('\0') {
        n += 1;
        let once = format(sql, &opts);
        for p in &once.problems {
            refused += 1;
            println!("REFUSED {}:{} {}\n{sql}\n", p.line, p.column, p.message);
        }
        let twice = format(&once.text, &opts);
        if twice.text != once.text {
            unstable += 1;
            println!("UNSTABLE\n{sql}\n--- once\n{}\n--- twice\n{}\n", once.text, twice.text);
        }
        out.push(once.text);
    }
    std::fs::write(&args[1], out.join("\0")).unwrap();
    println!("{n} scripts, {refused} statements refused, {unstable} not stable");
}
