impl Solution {
    pub fn friend_requests(n: i32, restrictions: Vec<Vec<i32>>, requests: Vec<Vec<i32>>) -> Vec<bool> {
        fn find(parent: &mut Vec<usize>, mut x: usize) -> usize {
            while parent[x] != x {
                parent[x] = parent[parent[x]];
                x = parent[x];
            }
            x
        }

        let n = n as usize;
        let mut parent: Vec<usize> = (0..n).collect();
        let mut result = Vec::with_capacity(requests.len());

        for req in &requests {
            let ru = find(&mut parent, req[0] as usize);
            let rv = find(&mut parent, req[1] as usize);

            if ru == rv {
                result.push(true);
                continue;
            }

            let mut ok = true;
            for r in &restrictions {
                let rx = find(&mut parent, r[0] as usize);
                let ry = find(&mut parent, r[1] as usize);
                if (rx == ru && ry == rv) || (rx == rv && ry == ru) {
                    ok = false;
                    break;
                }
            }

            if ok {
                parent[ru] = rv;
            }
            result.push(ok);
        }

        result
    }
}