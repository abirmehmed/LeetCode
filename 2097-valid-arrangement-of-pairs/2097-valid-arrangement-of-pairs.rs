use std::collections::HashMap;

impl Solution {
    pub fn valid_arrangement(pairs: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut adj: HashMap<i32, Vec<i32>> = HashMap::new();
        let mut deg: HashMap<i32, i32> = HashMap::new(); // out - in

        for p in &pairs {
            let (u, v) = (p[0], p[1]);
            adj.entry(u).or_default().push(v);
            *deg.entry(u).or_insert(0) += 1;
            *deg.entry(v).or_insert(0) -= 1;
        }

        // start at node with out - in == 1, else any node with an outgoing edge
        let mut start = pairs[0][0];
        for (&node, &d) in &deg {
            if d == 1 {
                start = node;
                break;
            }
        }

        let mut stack: Vec<i32> = vec![start];
        let mut path: Vec<i32> = Vec::with_capacity(pairs.len() + 1);

        while let Some(&u) = stack.last() {
            if let Some(next) = adj.get_mut(&u).and_then(|v| v.pop()) {
                stack.push(next);
            } else {
                path.push(u);
                stack.pop();
            }
        }

        path.reverse();

        let mut res: Vec<Vec<i32>> = Vec::with_capacity(pairs.len());
        for w in path.windows(2) {
            res.push(vec![w[0], w[1]]);
        }
        res
    }
}