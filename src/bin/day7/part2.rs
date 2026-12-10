use std::collections::HashMap;

use glam::{IVec2, ivec2};
use itertools::Itertools;

pub fn run(input: &str) {
    // parse every path
    // traverse every path with dfs
    // keep track of every location in the current chain
    // if a path we want to visit requires a location in the chain, ignore it (maybe we need to comeback?)
    // dfs with backtracking

    // you DO indeed need to comeback
    let mut paths = HashMap::<&str, Vec<SolverPath>>::new();
    for line in input.lines() {
        parse_paths(line, &mut paths);
    }

    let mut memoized = HashMap::<&str, IVec2>::new();
    let mut chain: Vec<&str> = Vec::new();
    let pos = resolve("X", &paths, &mut memoized, &mut chain).unwrap();

    println!("{},{}", pos.x, pos.y);
}

fn resolve<'a>(
    current: &'a str,
    paths: &'a HashMap<&str, Vec<SolverPath>>,
    memoized: &mut HashMap<&'a str, IVec2>,
    chain: &mut Vec<&'a str>,
) -> Option<IVec2> {
    if let Some(pos) = memoized.get(current) {
        eprintln!("resolved {current} from memory");
        return Some(*pos);
    }

    if chain.contains(&current) {
        eprintln!("{current} is already in chain, skipping...");
        return None;
    }

    eprintln!("resolving {current}...");
    chain.push(current);

    let possible_paths = &paths[current];
    for path in possible_paths {
        let pos = match path {
            SolverPath::Absolute(pos) => *pos,
            SolverPath::Relative {
                offset,
                relative_to,
            } => {
                let Some(pos) = resolve(relative_to, paths, memoized, chain) else {
                    continue;
                };
                pos + offset
            }
            SolverPath::Between(a, b) => {
                let Some(pos_a) = resolve(a, paths, memoized, chain) else {
                    continue;
                };

                let Some(pos_b) = resolve(b, paths, memoized, chain) else {
                    continue;
                };

                (pos_a + pos_b) / 2
            }
            SolverPath::Reflection(b, c) => {
                let Some(pos_b) = resolve(b, paths, memoized, chain) else {
                    continue;
                };

                let Some(pos_c) = resolve(c, paths, memoized, chain) else {
                    continue;
                };
                2 * pos_c - pos_b
            }
        };

        eprintln!("managed to resolve {current} from path {path:?}");
        memoized.insert(current, pos);
        chain.pop();
        return Some(pos);
    }

    eprintln!("couldn't resolve {current}");
    chain.pop();
    None
}

fn parse_position(s: &str) -> IVec2 {
    let (x, y) = s
        .split(',')
        .map(|num_str| num_str.parse::<i32>().unwrap())
        .collect_tuple()
        .unwrap();

    ivec2(x, y)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum SolverPath {
    Absolute(IVec2),
    Relative { offset: IVec2, relative_to: String },
    Between(String, String),
    Reflection(String, String),
}

fn parse_paths<'a>(s: &'a str, paths: &mut HashMap<&'a str, Vec<SolverPath>>) {
    let mut add_path = |loc: &'a str, path: SolverPath| paths.entry(loc).or_default().push(path);

    if s.contains("is at") {
        let (location, position) = s.split(" is at ").collect_tuple().unwrap();
        let pos = parse_position(position);
        add_path(location, SolverPath::Absolute(pos));
    } else if s.contains("is between") {
        let (c, a_and_b) = s.split(" is between ").collect_tuple().unwrap();
        let (a, b) = a_and_b.split(" and ").collect_tuple().unwrap();

        add_path(c, SolverPath::Between(a.to_string(), b.to_string()));
        add_path(a, SolverPath::Reflection(b.to_string(), c.to_string()));
        add_path(b, SolverPath::Reflection(a.to_string(), c.to_string()));
    } else {
        let (a, rest) = s.split(" is ").collect_tuple().unwrap();
        let (offset, b) = rest.split(" from ").collect_tuple().unwrap();
        let offset = parse_position(offset);

        add_path(
            a,
            SolverPath::Relative {
                offset,
                relative_to: b.to_string(),
            },
        );
        add_path(
            b,
            SolverPath::Relative {
                offset: -offset,
                relative_to: a.to_string(),
            },
        );
    }
}
