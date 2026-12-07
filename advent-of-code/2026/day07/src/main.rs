use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::read_to_string;
use std::hash::Hash;

use std::ops::{Add, Div, Mul, Sub};

#[derive(Debug, Hash, Clone, Copy, PartialEq, Eq)]
struct Coord {
    x: i32,
    y: i32,
}

impl Add for Coord {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        let c = Coord {
            x: self.x + other.x,
            y: self.y + other.y,
        };

        c
    }
}

#[derive(Debug, Hash, Clone, PartialEq, Eq)]
enum Instruction {
    IsAt(String, Coord),
    IsFrom(String, String, Coord),
    IsBetween(String, String, String),
}

impl Instruction {
    fn letter(&self) -> &str {
        match self {
            Instruction::IsAt(l, _) => l,
            Instruction::IsFrom(l, _, _) => l,
            Instruction::IsBetween(l, _, _) => l,
        }
    }
}

impl From<&str> for Coord {
    fn from(s: &str) -> Self {
        let parts: Vec<&str> = s.split(",").collect();
        Coord {
            x: parts[0].parse::<i32>().expect("a coord"),
            y: parts[1].parse::<i32>().expect("a coord"),
        }
    }
}

fn read_input(fp: &str) -> HashSet<Instruction> {
    let contents = read_to_string(fp).expect("a file to read");
    let mut res = HashSet::new();

    for line in contents.lines() {
        if line.trim().len() == 0 {
            continue;
        }

        let tokens: Vec<&str> = line.split_whitespace().collect();

        if line.contains("is at") {
            res.insert(Instruction::IsAt(
                tokens[0].to_string(),
                Coord::from(tokens[3]),
            ));
        } else if line.contains("from") {
            res.insert(Instruction::IsFrom(
                tokens[0].to_string(),
                tokens[4].to_string(),
                Coord::from(tokens[2]),
            ));
        } else if line.contains("between") {
            res.insert(Instruction::IsBetween(
                tokens[0].to_string(),
                tokens[3].to_string(),
                tokens[5].to_string(),
            ));
        } else {
            unreachable!("parsing error");
        }
    }

    res
}

fn find_isat(instructions: &HashSet<Instruction>, letter: &str) -> Option<Coord> {
    instructions.iter().find_map(|i| match i {
        Instruction::IsAt(l, c) if l == letter => Some(*c),
        _ => None,
    })
}

fn reduce(
    instructions: &HashSet<Instruction>,
    instruction: &Instruction,
) -> Option<Instruction> {
    match instruction {
        Instruction::IsAt(_, _) => None,
        Instruction::IsFrom(_, l, coord) => {
            let l_coord = find_isat(instructions, l)?;
            Some(Instruction::IsAt(
                instruction.letter().to_string(),
                *coord + l_coord,
            ))
        }
        Instruction::IsBetween(_, l1, l2) => {
            let l1_coord = find_isat(instructions, l1)?;
            let l2_coord = find_isat(instructions, l2)?;
            Some(Instruction::IsAt(
                instruction.letter().to_string(),
                Coord {
                    x: (l1_coord.x + l2_coord.x) / 2,
                    y: (l1_coord.y + l2_coord.y) / 2,
                },
            ))
        }
    }
}

fn enhance(instructions: &HashSet<Instruction>) -> Option<Instruction> {
    for instruction in instructions {
        match instruction {
            Instruction::IsFrom(letter, source, coord) => {
                // letter known, source missing => deduce source
                if let (Some(c), None) =
                    (find_isat(instructions, letter), find_isat(instructions, source))
                {
                    return Some(Instruction::IsAt(
                        source.clone(),
                        Coord {
                            x: c.x - coord.x,
                            y: c.y - coord.y,
                        },
                    ));
                }
            }
            Instruction::IsBetween(letter, l1, l2) => {
                // can't deduce anything unless the midpoint itself is known
                let mid = match find_isat(instructions, letter) {
                    Some(c) => c,
                    None => continue,
                };

                // l1 known, l2 missing => deduce l2
                if let (Some(c1), None) =
                    (find_isat(instructions, l1), find_isat(instructions, l2))
                {
                    return Some(Instruction::IsAt(
                        l2.clone(),
                        Coord {
                            x: 2 * mid.x - c1.x,
                            y: 2 * mid.y - c1.y,
                        },
                    ));
                }

                // l2 known, l1 missing => deduce l1
                if let (None, Some(c2)) =
                    (find_isat(instructions, l1), find_isat(instructions, l2))
                {
                    return Some(Instruction::IsAt(
                        l1.clone(),
                        Coord {
                            x: 2 * mid.x - c2.x,
                            y: 2 * mid.y - c2.y,
                        },
                    ));
                }
            }
            _ => {}
        }
    }

    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Frac {
    num: i128,
    den: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl Frac {
    fn new(num: i128, den: i128) -> Self {
        let g = gcd(num, den) * den.signum();
        Frac {
            num: num / g,
            den: den / g,
        }
    }
}

impl Sub for Frac {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Frac::new(self.num * other.den - other.num * self.den, self.den * other.den)
    }
}

impl Mul for Frac {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        Frac::new(self.num * other.num, self.den * other.den)
    }
}

impl Div for Frac {
    type Output = Self;

    fn div(self, other: Self) -> Self {
        Frac::new(self.num * other.den, self.den * other.num)
    }
}

// One linear equation: coefficient per location, and the right-hand side for x and for y.
type Row = (BTreeMap<usize, Frac>, [Frac; 2]);

// row -= f * other
fn sub_scaled(row: &mut Row, other: &Row, f: Frac) {
    for (&v, &c) in &other.0 {
        let n = row.0.get(&v).copied().unwrap_or(Frac::new(0, 1)) - f * c;
        if n.num == 0 {
            row.0.remove(&v);
        } else {
            row.0.insert(v, n);
        }
    }
    for i in 0..2 {
        row.1[i] = row.1[i] - f * other.1[i];
    }
}

// Solves all instructions together as one linear system (Gaussian elimination),
// and returns every location whose coordinates it fully determines.
fn solve_linear(instructions: &HashSet<Instruction>) -> HashMap<String, Coord> {
    let mut ids: HashMap<String, usize> = HashMap::new();
    // pivot location -> its row; no row contains another row's pivot
    let mut pivots: HashMap<usize, Row> = HashMap::new();

    for instruction in instructions {
        let mut id = |name: &str| {
            let next = ids.len();
            *ids.entry(name.to_string()).or_insert(next)
        };
        let (terms, rhs) = match instruction {
            Instruction::IsAt(l, c) => (vec![(id(l), 1)], *c),
            Instruction::IsFrom(l, s, d) => (vec![(id(l), 1), (id(s), -1)], *d),
            Instruction::IsBetween(l, a, b) => (
                vec![(id(l), 2), (id(a), -1), (id(b), -1)],
                Coord { x: 0, y: 0 },
            ),
        };

        let mut coeffs: BTreeMap<usize, i128> = BTreeMap::new();
        for (v, k) in terms {
            *coeffs.entry(v).or_insert(0) += k;
        }
        let mut row: Row = (
            coeffs
                .into_iter()
                .filter(|&(_, k)| k != 0)
                .map(|(v, k)| (v, Frac::new(k, 1)))
                .collect(),
            [Frac::new(rhs.x as i128, 1), Frac::new(rhs.y as i128, 1)],
        );

        // remove every known pivot from the new row
        let present: Vec<(usize, Frac)> = row
            .0
            .iter()
            .filter(|(v, _)| pivots.contains_key(v))
            .map(|(&v, &c)| (v, c))
            .collect();
        for (v, c) in present {
            sub_scaled(&mut row, &pivots[&v], c);
        }

        // nothing left: the line repeats what is already known
        let Some((&p, &c)) = row.0.iter().next() else {
            continue;
        };

        // make p the new pivot, with coefficient 1, and remove it from every other row
        for v in row.0.values_mut() {
            *v = *v / c;
        }
        for i in 0..2 {
            row.1[i] = row.1[i] / c;
        }
        for other in pivots.values_mut() {
            if let Some(&f) = other.0.get(&p) {
                sub_scaled(other, &row, f);
            }
        }
        pivots.insert(p, row);
    }

    // a location is determined when its row holds only itself
    ids.into_iter()
        .filter_map(|(name, v)| {
            let (coeffs, [x, y]) = pivots.get(&v)?;
            if coeffs.len() != 1 || x.den != 1 || y.den != 1 {
                return None;
            }
            Some((
                name,
                Coord {
                    x: x.num as i32,
                    y: y.num as i32,
                },
            ))
        })
        .collect()
}

fn solve1(instructions: &mut HashSet<Instruction>, part2: bool) -> String {
    loop {
        let mut changed = false;

        if part2 {
            if let Some(instr) = enhance(instructions) {
                instructions.insert(instr);
                continue;
            }
        }

        let current: Vec<Instruction> = instructions.iter().cloned().collect();

        for instr in current {
            if let Some(s) = reduce(instructions, &instr) {
                instructions.remove(&instr);
                instructions.insert(s);
                changed = true;
            }
        }

        if !changed {
            break;
        }
    }

    let (mut isat, mut isfrom, mut isbetween) = (0, 0, 0);

    for instruction in instructions.iter() {
        match instruction {
            Instruction::IsAt(_, _) => isat += 1,
            Instruction::IsBetween(_, _, _) => isbetween += 1,
            Instruction::IsFrom(_, _, _) => isfrom += 1,
        };
        println!("- {:?}", instruction);
    }

    println!("isat:{} isbetween:{} isfrom:{}", isat, isbetween, isfrom);

    let mut searched = "SHOVEL";
    if part2 {
        searched = "X";
    }

    // part 2 needs lines solved together: one line at a time cannot reach X
    let found = if part2 {
        solve_linear(instructions).get(searched).copied()
    } else {
        find_isat(instructions, searched)
    };

    match found {
        Some(c) => format!("{},{}", c.x, c.y),
        None => String::new(),
    }
}

fn main() {
    let mut instructions = read_input("input.txt");
    let res1 = solve1(&mut instructions, false);
    let res2 = solve1(&mut instructions, true);

    println!("#1 {}", res1);
    println!("#2 {}", res2);
}

#[test]
fn test_enhance_deduces_missing_between_extremity() {
    let mut instructions = HashSet::new();
    instructions.insert(Instruction::IsBetween(
        "D".to_string(),
        "E".to_string(),
        "B".to_string(),
    ));
    instructions.insert(Instruction::IsAt("D".to_string(), Coord { x: 5, y: 3 }));
    instructions.insert(Instruction::IsAt("E".to_string(), Coord { x: 1, y: 7 }));

    let result = enhance(&instructions);

    assert_eq!(
        result,
        Some(Instruction::IsAt("B".to_string(), Coord { x: 9, y: -1 }))
    );
}

#[test]
fn test_enhance_deduces_from_source_that_has_an_unresolved_definition() {
    // From input.txt: GG has its own line, but X is unknown, so only PPSS can place it.
    let mut instructions = HashSet::new();
    instructions.insert(Instruction::IsFrom(
        "PPSS".to_string(),
        "GG".to_string(),
        Coord { x: -119, y: -227 },
    ));
    instructions.insert(Instruction::IsBetween(
        "GG".to_string(),
        "X".to_string(),
        "DFVGMW".to_string(),
    ));
    instructions.insert(Instruction::IsAt("PPSS".to_string(), Coord { x: 10, y: 20 }));

    let result = enhance(&instructions);

    assert_eq!(
        result,
        Some(Instruction::IsAt("GG".to_string(), Coord { x: 129, y: 247 }))
    );
}

#[test]
fn test_solve_linear_combines_lines_that_share_unknowns() {
    // From input.txt: each line has several unknowns, but subtracting them gives SKHQF = VWKJR.
    let mut instructions = HashSet::new();
    instructions.insert(Instruction::IsAt(
        "VWKJR".to_string(),
        Coord { x: 16726, y: 19235 },
    ));
    instructions.insert(Instruction::IsBetween(
        "PJ".to_string(),
        "VWKJR".to_string(),
        "MJQTNJ".to_string(),
    ));
    instructions.insert(Instruction::IsBetween(
        "PJ".to_string(),
        "MJQTNJ".to_string(),
        "SKHQF".to_string(),
    ));

    let positions = solve_linear(&instructions);

    assert_eq!(
        positions.get("SKHQF"),
        Some(&Coord { x: 16726, y: 19235 })
    );
    // PJ and MJQTNJ stay undetermined and must not be reported
    assert_eq!(positions.get("PJ"), None);
    assert_eq!(positions.get("MJQTNJ"), None);
}

#[test]
fn test_read_input() {
    let mut instructions = read_input("input_test1.txt");
    solve1(&mut instructions, false);
}