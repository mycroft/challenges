use std::fs::read_to_string;

use std::collections::HashSet;

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy, PartialOrd, Ord)]
struct Point {
    x: i32,
    y: i32,
}

fn read_input(fp: &str) -> HashSet<Point> {
    let contents = read_to_string(fp).expect("a file to read");
    let mut hs = HashSet::new();

    for (j, line) in contents.lines().enumerate() {
        for (i, c) in line.chars().enumerate() {
            if c != '#' {
                continue;
            }
            hs.insert(Point {
                x: i as i32,
                y: j as i32,
            });
        }
    }

    hs
}

// from a given point, find for each other points with bigger x, y if
fn find_squares_by_point(hs: &HashSet<Point>, p: Point) -> usize {
    let mut res = 0;
    for o in hs {
        // excluding obvious
        if p.x >= o.x || p.y >= o.y || (o.y - p.y != o.x - p.x) {
            continue;
        }

        if !hs.contains(&Point { x: p.x, y: o.y }) || !hs.contains(&Point { x: o.x, y: p.y }) {
            continue;
        }

        res += 1;
    }
    res
}

fn find_squares_by_point_rotated(hs: &HashSet<Point>, p: Point) -> HashSet<Vec<Point>> {
    let mut squares: HashSet<Vec<Point>> = HashSet::new();
    for o in hs {
        // excluding obvious: my point is still on top
        if p.y >= o.y {
            continue;
        }

        let mut px = p.x;
        let mut shift = 0;
        let mut possible_shift = false;

        while px >= 0 {
            shift = p.x - px;
            let np = Point {
                x: p.x - shift,
                y: p.y,
            };
            let no = Point {
                x: o.x + shift,
                y: o.y,
            };

            if no.y - np.y == no.x - np.x {
                possible_shift = true;
                break;
            }

            px -= 1;
        }

        if !possible_shift {
            continue;
        }

        if !hs.contains(&Point {
            x: p.x - shift,
            y: o.y - shift,
        }) {
            continue;
        }

        if !hs.contains(&Point {
            x: o.x + shift,
            y: p.y + shift,
        }) {
            continue;
        }

        let mut ns: Vec<Point> = [
            p,
            o.clone(),
            Point {
                x: p.x - shift,
                y: o.y - shift,
            },
            Point {
                x: o.x + shift,
                y: p.y + shift,
            },
        ]
        .into();
        ns.sort();

        if !squares.contains(&ns) {
            squares.insert(ns);
        }
    }

    squares
}

fn solve1(fp: &str) -> usize {
    let map = read_input(fp);
    let mut res = 0;

    for p in &map {
        res += find_squares_by_point(&map, *p);
    }

    res
}

fn solve2(fp: &str) -> usize {
    let map = read_input(fp);
    let mut allsq: HashSet<Vec<Point>> = HashSet::new();

    for p in &map {
        let sqs = find_squares_by_point_rotated(&map, *p);
        for sq in sqs {
            if !allsq.contains(&sq) {
                allsq.insert(sq);
            }
        }
    }

    allsq.len()
}

fn main() {
    let res1 = solve1("input.txt");
    let res2 = solve2("input.txt");

    println!("#1 {}", res1);
    println!("#1 {}", res2);
}

#[test]
fn test_read_input() {
    assert!(true);
}

#[test]
fn test_find_squares_by_point() {
    assert_eq!(
        1,
        find_squares_by_point(&read_input("input_test0.txt"), Point { x: 0, y: 0 })
    )
}

#[test]
fn test_solve1() {
    assert_eq!(1, solve1("input_test0.txt"));
    assert_eq!(1, solve1("input_test1.txt"));
    assert_eq!(1, solve1("input_test2.txt"));
    assert_eq!(1, solve1("input_test3.txt"));

    assert_eq!(2, solve1("input_test4.txt"));
    assert_eq!(2, solve1("input_test5.txt"));
    assert_eq!(2, solve1("input_test6.txt"));
    assert_eq!(2, solve1("input_test7.txt"));

    assert_eq!(5, solve1("input_test8.txt"));
    assert_eq!(30, solve1("input_test9.txt"));
}

#[test]
fn test_find_squres_by_point_rotated() {
    assert_eq!(
        1,
        find_squares_by_point_rotated(&read_input("input_test11.txt"), Point { x: 1, y: 0 }).len()
    );
}

#[test]
fn test_solve2() {
    assert_eq!(1, solve2("input_test10.txt"));
    assert_eq!(1, solve2("input_test11.txt"));
    assert_eq!(1, solve2("input_test12.txt"));
    assert_eq!(1, solve2("input_test13.txt"));

    assert_eq!(6, solve2("input_test14.txt"));
    assert_eq!(6, solve2("input_test15.txt"));

    assert_eq!(5, solve2("input_test16.txt"));
}
