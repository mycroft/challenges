use std::collections::HashSet;

#[derive(Debug, Clone, Copy)]
enum Button {
    A(u8),
    Mul(u8),
    Div(u8),
    Replace(u8, u8),
    Oct,
    Bksp,
}

fn oct(n: u32) -> u32 {
    let mut n = n;
    let mut res = 0;
    let mut i = 0;

    while n != 0 {
        res += (n % 8) * u32::pow(10, i);
        i += 1;
        n /= 8;
    }

    res
}

fn rep(n: u32, before: u32, after: u32) -> u32 {
    let mut n = n;
    let mut res = 0;
    let mut i = 0;

    if n == 0 && before == 0 {
        return after;
    }

    while n != 0 {
        let mut r = n % 10;

        if r == before {
            r = after;
        }

        res += u32::pow(10, i) * r;

        i += 1;
        n /= 10;
    }

    res
}

fn apply(b: Button, n: u32) -> u32 {
    match b {
        Button::A(x) => n * 10 + x as u32,
        Button::Mul(x) => n * x as u32,
        Button::Div(x) => n / x as u32,
        Button::Bksp => n / 10,
        Button::Oct => oct(n),
        Button::Replace(before, after) => rep(n, before as u32, after as u32),
    }
}

fn solve1(buttons: &[Button], endless: bool) -> u32 {
    let mut numbers: HashSet<u32> = HashSet::new();
    numbers.insert(0);

    let mut iterations = 3;

    loop {
        let mut new_numbers: HashSet<u32> = HashSet::new();

        for n in &numbers {
            for b in buttons {
                let n = apply(*b, *n);
                if !new_numbers.contains(&n) {
                    new_numbers.insert(n);
                }
            }
        }

        let mut added = false;
        for num in new_numbers {
            if !numbers.contains(&num) && num < 10000 {
                numbers.insert(num);
                added = true;
            }
        }

        if added == false {
            break;
        }

        iterations -= 1;
        if !endless && iterations == 0 {
            break;
        }
    }

    numbers.iter().sum()
}

fn main() {
    // Not doing the parsing today.
    let buttons = [
        Button::A(6),
        Button::Bksp,
        Button::Mul(8),
        Button::A(9),
        Button::Replace(1, 9),
        Button::Replace(0, 4),
        Button::Div(3),
        Button::Mul(9),
        Button::Oct,
    ];

    let res1 = solve1(&buttons, false);
    let res2 = solve1(&buttons, true);

    println!("#1 {}", res1); // 27797
    println!("#2 {}", res2); // 37974037
}

#[test]
fn test_solve1() {
    let buttons = [
        Button::A(9),
        Button::Mul(9),
        Button::Div(2),
        Button::Replace(1, 9),
        Button::Oct,
        Button::Bksp,
    ];

    assert_eq!(4268, solve1(&buttons, false));
    assert_eq!(35332647, solve1(&buttons, true));
}

#[test]
fn test_oct() {
    assert_eq!(10, oct(8));
    assert_eq!(11, oct(9));
    assert_eq!(173, oct(123));
}

#[test]
fn test_replace() {
    assert_eq!(133, rep(123, 2, 3));
    assert_eq!(4, rep(0, 0, 4));
}
