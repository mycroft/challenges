use std::collections::HashMap;
use std::collections::VecDeque;
use std::fs::read_to_string;

fn read_input(fp: &str) -> Vec<char> {
    let instructions = read_to_string(fp).expect("a file to read as input");
    instructions.trim().chars().collect()
}

fn solve1(instructions: &[char]) -> u32 {
    let mut pattern: VecDeque<char> = ['r', 'o', 'y', 'g', 'b', 'v'].into();
    let mut steps = 0;

    for instruction in instructions {
        let mut initial = true;

        while *instruction != pattern[0] || initial {
            let l = pattern.pop_front().expect("non empty list");
            pattern.push_back(l);
            steps += 1;

            initial = false;
        }
    }

    steps
}

fn solve2(instructions: &[char]) -> u32 {
    let mut final_instructions: Vec<char> = Vec::new();
    let mut map: HashMap<char, usize> = HashMap::new();
    let pattern: VecDeque<char> = ['o', 'y', 'g', 'b', 'v', 'r'].into();

    for instruction in instructions {
        *map.entry(*instruction).or_insert(0) += 1;
    }

    while final_instructions.len() != instructions.len() {
        let mut i = pattern.len() - 1;

        loop {
            let e = map.get(&pattern[i]);
            if e == None {
                i -= 1;
                continue;
            }
            if *e.unwrap() != 0 {
                final_instructions.push(pattern[i]);
                *map.entry(pattern[i]).or_insert(0) -= 1;
                break;
            }

            i -= 1;
        }
    }

    solve1(&final_instructions)
}

fn main() {
    let instructions = read_input("input.txt");
    let res1 = solve1(&instructions);
    let res2 = solve2(&instructions);

    println!("#1 {}", res1);
    println!("#2 {}", res2);
}

#[test]
fn test_read_input() {
    let instructions = read_input("input.txt");
    assert_eq!(990, instructions.len());
}

#[test]
fn test_solve1() {
    assert_eq!(16, solve1(&"obbvb".chars().collect::<Vec<char>>()));
    assert_eq!(11, solve1(&"roygbv".chars().collect::<Vec<char>>()));
    assert_eq!(30, solve1(&"vbgyor".chars().collect::<Vec<char>>()));
    assert_eq!(35, solve1(&"vvvvvv".chars().collect::<Vec<char>>()));
}

#[test]
fn test_solve2() {
    assert_eq!(32, solve2(&"rybryb".chars().collect::<Vec<char>>()));
    assert_eq!(33, solve2(&"rvvvbg".chars().collect::<Vec<char>>()));
    assert_eq!(55, solve2(&"groovyyoyo".chars().collect::<Vec<char>>()));
    assert_eq!(
        103,
        solve2(&"roygbvroygbvroygbv".chars().collect::<Vec<char>>())
    );
}
