use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};

type Graph = HashMap<usize, Vec<usize>>;
type Point = (isize, isize);

fn parse(input: &str) -> Graph {
    let mut graph: Graph = HashMap::new();
    for line in input.lines() {
        let (source, targets) = line.split_once('-').unwrap();
        let source = source.parse::<usize>().unwrap();
        for target in targets.split(',').map(|s| s.parse::<usize>().unwrap()) {
            graph.entry(source).or_default().push(target);
            graph.entry(target).or_default().push(source);
        }
    }

    graph
}

fn part1(graph: &Graph) -> usize {
    graph
        .keys()
        .copied()
        .min_by_key(|&node| distances(node, graph).into_values().max().unwrap())
        .expect("graph must contain at least one node")
}

fn distances(start: usize, adjacency: &Graph) -> HashMap<usize, usize> {
    let mut dist = HashMap::with_capacity(adjacency.len());
    dist.insert(start, 0);
    let mut queue = VecDeque::from([start]);

    while let Some(u) = queue.pop_front() {
        let next_distance = dist[&u] + 1;
        for &v in &adjacency[&u] {
            if let Entry::Vacant(entry) = dist.entry(v) {
                entry.insert(next_distance);
                queue.push_back(v);
            }
        }
    }

    dist
}

fn orientations((x, y): Point) -> [Point; 8] {
    [
        (x, y),
        (x, -y),
        (-x, y),
        (-x, -y),
        (y, x),
        (y, -x),
        (-y, x),
        (-y, -x),
    ]
}

fn part2(graph: &Graph, (one, two, three): (Point, Point, Point), target: usize) -> Point {
    let mut corners = graph
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&id, _)| id);

    let origin = corners.next().unwrap();
    let from_origin = distances(origin, graph);
    let adjacent = corners.min_by_key(|id| from_origin[id]).unwrap();
    let from_adjacent = distances(adjacent, graph);
    let width = from_origin[&adjacent] as isize;

    let local = |id| {
        let a = from_origin[&id] as isize;
        let b = from_adjacent[&id] as isize;
        let x = (a - b + width) / 2;
        (x, a - x)
    };

    let (x1, y1) = local(1);
    let positions = |id| {
        let (x, y) = local(id);
        orientations((x - x1, y - y1)).map(|(dx, dy)| (one.0 + dx, one.1 + dy))
    };
    let [twos, threes, targets] = [2, 3, target].map(positions);

    let orientation = (0..twos.len())
        .find(|&i| twos[i] == two && threes[i] == three)
        .expect("one of the orientations matches");
    targets[orientation]
}

fn main() {
    let graph = parse(include_str!("input-real"));
    println!("Part 1: {}", part1(&graph));

    let (x, y) = part2(&graph, ((47, 30), (29, 59), (56, 35)), 2026);
    println!("Part 2: {x},{y}");
}

#[cfg(test)]
mod tests {
    use super::{parse, part1, part2};

    #[test]
    fn test_example() {
        let graph = parse(include_str!("input-sample"));
        assert_eq!(6, part1(&graph));
        assert_eq!((12, 22), part2(&graph, ((11, 20), (10, 22), (12, 20)), 7));
    }
}
