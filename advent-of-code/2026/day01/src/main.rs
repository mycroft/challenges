use std::collections::HashMap;
use std::fs::read_to_string;

fn read_input(fp: &str) -> Vec<u32> {
    read_to_string(fp)
        .expect("an input file")
        .lines()
        .map(|x| x.parse().expect("a converted number"))
        .collect()
}

fn solve(fp: &str) -> (u32, u32) {
    let numbers = read_input(fp);
    let mut m = HashMap::new();

    for number in numbers {
        *m.entry(number).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = m.iter().collect();
    entries.sort_by(|a, b| b.1.cmp(a.1));

    let top = entries
        .iter()
        .take(3)
        .map(|(k, _)| *k)
        .fold(1, |t, v| t * v);

    let bottom = entries
        .iter()
        .rev()
        .take(3)
        .map(|(k, _)| *k)
        .fold(1, |t, v| t * v);

    (top, bottom)
}

fn main() {
    let (res1, res2) = solve("input.txt");

    println!("#1 {}", res1);
    println!("#1 {}", res2);
}

#[test]
fn test_read_input() {
    let numbers = read_input("input_test0.txt");
    assert_eq!(21, numbers.len())
}

#[test]
fn test_solve() {
    let (top, bottom) = solve("input_test0.txt");

    assert_eq!(186276, top);
    assert_eq!(193050, bottom);
}
