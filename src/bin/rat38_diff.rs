//! Differential driver for the Rat38 Python lane. Test-only; not a public
//! API. Reads tab-separated operation lines on stdin and prints one result
//! line per input, exactly as the 11 December prototype did. The OP 007V
//! operations use the same five fields: `pow` puts the decimal exponent in
//! field 4; `floor`/`ceil`/`trunc` ignore fields 4–5; their integer result is
//! printed as balanced digits.

use std::cmp::Ordering;
use std::io::{self, BufRead};

use rat38::Rat38;

fn parse_digits(s: &str) -> Option<Vec<i8>> {
    if s == "_" {
        return Some(Vec::new());
    }
    s.split(',').map(|x| x.parse::<i8>().ok()).collect()
}

fn parse_rat(num: &str, den: &str) -> Option<Rat38> {
    Rat38::from_digits(&parse_digits(num)?, &parse_digits(den)?).ok()
}

fn fmt(digits: &[i8]) -> String {
    if digits.is_empty() {
        "_".to_string()
    } else {
        digits
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join(",")
    }
}

fn pair(r: &Rat38) -> String {
    format!("{}|{}", fmt(r.num_digits()), fmt(r.den_digits()))
}

fn main() {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line.expect("stdin line");
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() != 5 {
            println!("ERR");
            continue;
        }
        let op = fields[0];
        let a = parse_rat(fields[1], fields[2]);
        let b = parse_rat(fields[3], fields[4]);
        let exp = fields[3].parse::<i32>().ok();

        let result: Option<String> = (move || {
            match op {
                "roundtrip" => Some(pair(&a?)),
                "neg" => Some(pair(&a?.checked_neg().ok()?)),
                "pow" => {
                    let a = a?;
                    a.checked_pow(exp?).ok().map(|x| pair(&x))
                }
                "sqrt" => {
                    let a = a?;
                    a.checked_sqrt().ok().map(|x| pair(&x))
                }
                "floor" => {
                    let a = a?;
                    a.checked_floor().ok().map(|v| fmt(v.as_digits()))
                }
                "ceil" => {
                    let a = a?;
                    a.checked_ceil().ok().map(|v| fmt(v.as_digits()))
                }
                "trunc" => {
                    let a = a?;
                    a.checked_trunc().ok().map(|v| fmt(v.as_digits()))
                }
                "cmp" => {
                    let a = a?;
                    let b = b?;
                    a.checked_cmp(&b).ok().map(|ord| match ord {
                        Ordering::Less => "less".to_string(),
                        Ordering::Equal => "equal".to_string(),
                        Ordering::Greater => "greater".to_string(),
                    })
                }
                "add" | "sub" | "mul" | "div" => {
                    let a = a?;
                    let b = b?;
                    let r = match op {
                        "add" => a.checked_add(&b),
                        "sub" => a.checked_sub(&b),
                        "mul" => a.checked_mul(&b),
                        "div" => a.checked_div(&b),
                        _ => unreachable!(),
                    };
                    r.ok().map(|x| pair(&x))
                }
                _ => None,
            }
        })();

        println!("{}", result.unwrap_or_else(|| "ERR".to_string()));
    }
}
