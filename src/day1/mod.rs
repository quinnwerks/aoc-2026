use std::cmp::Ordering;
use std::collections::HashMap;
use std::fs::read_to_string;

#[derive(Debug)]
pub struct Solution {
    _part1: u64,
    _part2: u64,
}

pub fn read_lines(filename: &str) -> Vec<u64> {
    read_to_string(filename)
        .unwrap()
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .collect()
}

pub fn solution(ids: Vec<u64>) -> Solution {
    let mut map: HashMap<u64, Gizmo> = HashMap::new();
    for id in ids {
        map.entry(id)
            .and_modify(|e| e.increment())
            .or_insert(Gizmo::new(id));
    }

    let mut rank: Vec<Gizmo> = map.into_values().collect();
    rank.sort();
    let num_ids = rank.len();
    if rank.len() < 3 {
        panic!("Not a valid list of ids")
    }

    println!(
        "Top Gizmos: #1: {:?}, #2: {:?}, #3: {:?}",
        rank[0], rank[1], rank[2]
    );
    println!(
        "Bottom Gizmos: #1: {:?}, #2: {:?}, #3: {:?}",
        rank[num_ids - 1],
        rank[num_ids - 2],
        rank[num_ids - 3]
    );

    Solution {
        _part1: rank[0].id * rank[1].id * rank[2].id,
        _part2: rank[num_ids - 1].id * rank[num_ids - 2].id * rank[num_ids - 3].id,
    }
}

#[derive(Debug, Eq, PartialEq)]
struct Gizmo {
    id: u64,
    count: u64,
}

impl Gizmo {
    fn new(id: u64) -> Self {
        Self { id, count: 1 }
    }

    fn increment(&mut self) {
        self.count += 1
    }
}

impl PartialOrd for Gizmo {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(other.count.cmp(&self.count))
    }
}

impl Ord for Gizmo {
    fn cmp(&self, other: &Self) -> Ordering {
        other.count.cmp(&self.count)
    }
}
