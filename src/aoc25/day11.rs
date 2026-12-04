use rustc_hash::FxHashMap;
use crate::PuzzleResult;

pub fn part1(string: &str) -> PuzzleResult {
    let graph = parse(string);
    let mut cache = FxHashMap::default();
    let count = dfs(&graph, &mut cache, "you", "out");
    PuzzleResult::USize(count)
}

pub fn part2(string: &str) -> PuzzleResult {
    let graph = parse(string);
    let dac_fft = dfs(&graph, &mut FxHashMap::default(), "dac", "fft");
    let result = if dac_fft != 0 {
        let svr_dac = dfs(&graph, &mut FxHashMap::default(), "svr", "dac");
        let fft_out = dfs(&graph, &mut FxHashMap::default(), "fft", "out");
        dac_fft * svr_dac * fft_out
    } else {
        let svr_fft = dfs(&graph, &mut FxHashMap::default(), "svr", "fft");
        let fft_dac = dfs(&graph, &mut FxHashMap::default(), "fft", "dac");
        let dac_out = dfs(&graph, &mut FxHashMap::default(), "dac", "out");
        svr_fft * fft_dac * dac_out
    };
    PuzzleResult::USize(result)
}

fn parse(string: &str) -> Graph<'_> {
    let mut graph = FxHashMap::default();
    string.lines()
        .for_each(|l| {
            let key = &l[0..3];
            let routes = l[4..].split_whitespace().collect::<Vec<_>>();
            graph.insert(key, routes);
        });
    graph
}

type Graph<'a> = FxHashMap<&'a str, Vec<&'a str>>;

fn dfs<'a>(graph: &Graph<'a>,
           cache: &mut FxHashMap<(&'a str, &'a str), usize>,
           node: &'a str,
           end: &'a str) -> usize {
    if node == end {
        return 1;
    }
    if !graph.contains_key(node) {
        return 0;
    }
    if cache.contains_key(&(node, end)) {
        return *cache.get(&(node, end)).unwrap_or(&0);
    }
    let mut result = 0;
    for out in graph.get(node).unwrap() {
        result += dfs(graph, cache, out, end);
    }
    cache.insert((node, end), result);
    result
}

const EXAMPLE: &str = "\
aaa: you hhh
you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out
";

crate::aoc! {
    part1 { EXAMPLE => 5 }
}
