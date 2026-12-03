impl Solution {
    pub fn sort_items(n: i32, m: i32, group: Vec<i32>, before_items: Vec<Vec<i32>>) -> Vec<i32> {
        let n = n as usize;
        let mut g: Vec<usize> = Vec::with_capacity(n);
        let mut total = m as usize;
        for i in 0..n {
            if group[i] == -1 {
                g.push(total);
                total += 1;
            } else {
                g.push(group[i] as usize);
            }
        }

        fn topo(nodes: usize, adj: &Vec<Vec<usize>>, indeg: &mut Vec<usize>) -> Vec<usize> {
            let mut q: Vec<usize> = (0..nodes).filter(|&v| indeg[v] == 0).collect();
            let mut head = 0;
            while head < q.len() {
                let u = q[head];
                head += 1;
                for &v in &adj[u] {
                    indeg[v] -= 1;
                    if indeg[v] == 0 {
                        q.push(v);
                    }
                }
            }
            if q.len() == nodes { q } else { Vec::new() }
        }

        let mut item_adj: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut item_indeg = vec![0usize; n];
        let mut grp_adj: Vec<Vec<usize>> = vec![Vec::new(); total];
        let mut grp_indeg = vec![0usize; total];

        for i in 0..n {
            for &b in &before_items[i] {
                let b = b as usize;
                item_adj[b].push(i);
                item_indeg[i] += 1;
                if g[b] != g[i] {
                    grp_adj[g[b]].push(g[i]);
                    grp_indeg[g[i]] += 1;
                }
            }
        }

        let item_order = topo(n, &item_adj, &mut item_indeg);
        if item_order.is_empty() {
            return Vec::new();
        }
        let grp_order = topo(total, &grp_adj, &mut grp_indeg);
        if grp_order.is_empty() {
            return Vec::new();
        }

        // bucket items by group, preserving item topological order
        let mut members: Vec<Vec<i32>> = vec![Vec::new(); total];
        for &it in &item_order {
            members[g[it]].push(it as i32);
        }

        let mut res = Vec::with_capacity(n);
        for &gr in &grp_order {
            res.extend_from_slice(&members[gr]);
        }
        res
    }
}