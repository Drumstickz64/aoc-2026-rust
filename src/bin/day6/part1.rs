use itertools::Itertools;
use petgraph::{algo, graphmap::UnGraphMap};

pub fn run(input: &str) {
    let mut graph = UnGraphMap::<u32, ()>::new();

    for line in input.lines() {
        let (id_segment, connections_segment) = line.split('-').collect_tuple().unwrap();
        let id: u32 = id_segment.parse().unwrap();
        graph.add_node(id);

        for connection in connections_segment
            .split(',')
            .map(|con_id| con_id.parse::<u32>().unwrap())
        {
            graph.add_edge(id, connection, ());
        }
    }

    let result = graph
        .nodes()
        .min_by_key(|node| {
            *algo::dijkstra(&graph, *node, None, |_| 1)
                .values()
                .max()
                .unwrap()
        })
        .unwrap_or(0);

    println!("{result}");
}

// 4---9---16--12--2
// |   |   |   |   |
// 1---6---17--13--5
// |   |   |   |   |
// 19--20--21--22--23
// |   |   |   |   |
// 3---8---18--15--7
// |   |   |   |   |
// 3---8---18--15--7
