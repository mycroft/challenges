use std::fs::read_to_string;

fn read_input(fd: &str) -> Vec<String> {
    read_to_string(fd)
        .expect("an input file")
        .lines()
        .map(|x| x.to_string())
        .collect::<Vec<String>>()
}

fn solve_item(s: &str) -> usize {
    let mut size: usize = 1;

    // let's try all sizes
    loop {
        // on each try, let's create a vector of this size to write down letters.
        let mut letters: Vec<char> = Vec::with_capacity(size);
        let mut possible = true;
        for _ in 0..size {
            letters.push('?');
        }

        // for each char in 's', let's find out if that can be put in letters
        for (i, c) in s.chars().enumerate() {
            if c == '?' {
                continue;
            }

            if letters[i % size] == '?' || letters[i % size] == c {
                letters[i % size] = c; // yeah I know.
                continue;
            }

            possible = false;
            // println!(
            //     "{} {} {} {:?} ~> not possible {:?} {:?} {}",
            //     s,
            //     c,
            //     i,
            //     letters,
            //     letters[i % size] == '?',
            //     letters[i % size] == c,
            //     letters[i % size],
            // );
            break;
        }

        if possible {
            // println!("possible: {:?}", letters);
            break;
        }

        size += 1;
    }

    size
}

fn solve1(bars: &[String]) -> usize {
    bars.iter().map(|x| solve_item(x)).sum()
}

fn solve2(bars: &[String]) -> usize {
    let mut s = String::new();

    let _: () = bars.iter().map(|x| s.push_str(&x)).collect();

    solve_item(&s)
}

fn main() {
    let input = read_input("input.txt");

    println!("#1 {}", solve1(&input));
    println!("#2 {}", solve2(&input));
}

#[test]
fn test_solve_item() {
    assert_eq!(3, solve_item("rgbrgbrgbr"));
    assert_eq!(2, solve_item("?rv"));
    assert_eq!(5, solve_item("o??v???y"));
    assert_eq!(4, solve_item("??bg?v??"));
    assert_eq!(1, solve_item("??b?????"));
    assert_eq!(1, solve_item("???"));
}
