use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::read_to_string;

type Pt = (i64, i64);

fn manhattan(a: Pt, b: Pt) -> i64 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

fn read_input(fp: &str) -> HashMap<usize, Vec<usize>> {
    let mut res = HashMap::new();

    let contents = read_to_string(fp).expect("a file to read");
    for line in contents.lines() {
        if line.len() == 0 {
            continue;
        }
        let parts: Vec<&str> = line.split('-').collect();

        let i: usize = parts[0].parse().expect("an usize");
        let right_parts: Vec<&str> = parts[1].split(',').collect();

        for j in right_parts {
            let j: usize = j.parse().expect("an usize");

            res.entry(i).or_insert(Vec::new()).push(j);
            res.entry(j).or_insert(Vec::new()).push(i);
        }
    }

    res
}

fn solve1(grid: &HashMap<usize, Vec<usize>>) -> usize {
    // lets remove 'sides' (ie: 2 or 3 connexions)
    let mut grid = grid.clone();
    loop {
        if grid.len() == 1 {
            break;
        }

        let mut removed_values: HashSet<usize> = HashSet::new();

        for (k, e) in &mut grid {
            if e.len() <= 3 {
                removed_values.insert(*k);
            }
        }

        // let's clean grid.
        for removed_value in &removed_values {
            grid.remove(&removed_value);
        }

        for (_, e) in &mut grid {
            for removed_value in &removed_values {
                let idx = e.iter().position(|x| x == removed_value);
                if idx.is_some() {
                    e.remove(idx.unwrap());
                }
            }
        }
    }

    let v: Vec<&usize> = grid.keys().collect();
    *v[0]
}

// Assigns grid coordinates to every light. Starts at a corner (two wires),
// puts it at (0,0) and its two neighbours on the axes, then walks the grid:
// an unplaced neighbour w of v is collinear with any placed neighbour u of v
// when u and w share exactly one common neighbour, and perpendicular when
// they share two.
fn embed(grid: &HashMap<usize, Vec<usize>>) -> HashMap<usize, Pt> {
    let corner = *grid
        .iter()
        .filter(|(_, wires)| wires.len() == 2)
        .map(|(id, _)| id)
        .min()
        .unwrap();
    let mut neighbours = grid[&corner].clone();
    neighbours.sort();

    let mut coords = HashMap::from([
        (corner, (0, 0)),
        (neighbours[0], (0, 1)),
        (neighbours[1], (1, 0)),
    ]);
    let mut occupied: HashSet<Pt> = coords.values().copied().collect();
    let mut queue: VecDeque<usize> = neighbours.into();

    while let Some(v) = queue.pop_front() {
        let (vx, vy) = coords[&v];
        let u = grid[&v]
            .iter()
            .copied()
            .find(|z| coords.contains_key(z))
            .unwrap();
        let (ux, uy) = coords[&u];
        let (dx, dy) = (vx - ux, vy - uy);

        let mut wires = grid[&v].clone();
        wires.sort();
        for w in wires {
            if coords.contains_key(&w) {
                continue;
            }
            // u and w are both neighbours of v: one shared neighbour means a
            // straight line through v, two means a right angle.
            let shared = grid[&u].iter().filter(|z| grid[&w].contains(z)).count();
            let candidates: Vec<Pt> = match shared {
                1 => vec![(2 * vx - ux, 2 * vy - uy)],
                2 => vec![(vx + dy, vy - dx), (vx - dy, vy + dx)],
                _ => panic!("light {w}: unexpected geometry"),
            };
            let valid: Vec<Pt> = candidates
                .into_iter()
                .filter(|c| {
                    !occupied.contains(c)
                        && grid[&w].iter().all(|z| {
                            !coords.contains_key(z) || manhattan(coords[z], *c) == 1
                        })
                })
                .collect();
            assert_eq!(valid.len(), 1, "ambiguous placement for light {w}");
            coords.insert(w, valid[0]);
            occupied.insert(valid[0]);
            queue.push_back(w);
        }
    }

    // Verify: every wire is a unit step and the lights fill their bounding box
    // exactly, which together prove this is a faithful grid embedding.
    assert_eq!(coords.len(), grid.len());
    for (a, wires) in grid {
        for b in wires {
            assert_eq!(manhattan(coords[a], coords[b]), 1);
        }
    }
    let xs: Vec<i64> = coords.values().map(|p| p.0).collect();
    let ys: Vec<i64> = coords.values().map(|p| p.1).collect();
    let area = (xs.iter().max().unwrap() - xs.iter().min().unwrap() + 1)
        * (ys.iter().max().unwrap() - ys.iter().min().unwrap() + 1);
    assert_eq!(coords.len() as i64, area);

    coords
}

// Maps the light `target` into the frame where the anchored lights sit at the
// given coordinates, using the rigid transform (rotation, flip or both)
// defined by the three anchors.
fn solve2(
    grid: &HashMap<usize, Vec<usize>>,
    anchors: [(usize, Pt); 3],
    target: usize,
) -> Pt {
    let coords = embed(grid);
    let (id1, t1) = anchors[0];
    let (id2, t2) = anchors[1];
    let (id3, t3) = anchors[2];
    let (p1, p2, p3) = (coords[&id1], coords[&id2], coords[&id3]);

    let d = (p2.0 - p1.0, p2.1 - p1.1);
    let r = (p3.0 - p1.0, p3.1 - p1.1);
    let td = (t2.0 - t1.0, t2.1 - t1.1);
    let tr = (t3.0 - t1.0, t3.1 - t1.1);
    let det = d.0 * r.1 - d.1 * r.0;
    assert_ne!(det, 0);

    // The anchor triangles must be congruent, otherwise the given coordinates
    // cannot come from a rigid transform of the grid.
    assert_eq!(d.0 * d.0 + d.1 * d.1, td.0 * td.0 + td.1 * td.1);
    assert_eq!(r.0 * r.0 + r.1 * r.1, tr.0 * tr.0 + tr.1 * tr.1);
    assert_eq!(d.0 * r.0 + d.1 * r.1, td.0 * tr.0 + td.1 * tr.1);

    // M = [td tr] * inv([d r]), kept as numerator / det.
    let m = [
        (td.0 * r.1 - tr.0 * d.1, tr.0 * d.0 - td.0 * r.0),
        (td.1 * r.1 - tr.1 * d.1, tr.1 * d.0 - td.1 * r.0),
    ];
    let v = (coords[&target].0 - p1.0, coords[&target].1 - p1.1);
    let x = m[0].0 * v.0 + m[0].1 * v.1;
    let y = m[1].0 * v.0 + m[1].1 * v.1;
    assert_eq!(x % det, 0);
    assert_eq!(y % det, 0);

    (t1.0 + x / det, t1.1 + y / det)
}

fn main() {
    let grid = read_input("input.txt");
    println!("#1 {}", solve1(&grid));
    let (x, y) = solve2(&grid, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026);
    println!("#2 {x},{y}");
}

#[test]
fn test_solve1() {
    let grid = read_input("input_test1.txt");
    assert_eq!(6, solve1(&grid));
}

#[test]
fn test_solve2() {
    // A 3x3 grid of lights numbered 1..9 row by row. Anchoring lights 1, 2
    // and 9 to (100,200), (100,201) and (102,202) is the identity transform
    // shifted by (100,200), so light 6 (at grid offset (1,2) from light 1)
    // lands at (101,202).
    let grid = read_input("input_test2.txt");
    let anchors = [(1, (100, 200)), (2, (100, 201)), (9, (102, 202))];
    assert_eq!((101, 202), solve2(&grid, anchors, 6));
}

