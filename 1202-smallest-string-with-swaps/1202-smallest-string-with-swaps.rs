impl Solution {
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        fn find(parent: &mut Vec<usize>, mut x: usize) -> usize {
            while parent[x] != x {
                parent[x] = parent[parent[x]];
                x = parent[x];
            }
            x
        }

        let bytes = s.as_bytes();
        let n = bytes.len();
        let mut parent: Vec<usize> = (0..n).collect();

        for p in &pairs {
            let a = find(&mut parent, p[0] as usize);
            let b = find(&mut parent, p[1] as usize);
            if a != b {
                parent[a] = b;
            }
        }

        // group indices by root (indices are pushed in ascending order)
        let mut groups: Vec<Vec<usize>> = vec![Vec::new(); n];
        for i in 0..n {
            let r = find(&mut parent, i);
            groups[r].push(i);
        }

        let mut res = vec![0u8; n];
        for idx in &groups {
            if idx.is_empty() {
                continue;
            }
            let mut chars: Vec<u8> = idx.iter().map(|&i| bytes[i]).collect();
            chars.sort_unstable();
            for (k, &i) in idx.iter().enumerate() {
                res[i] = chars[k];
            }
        }

        String::from_utf8(res).unwrap()
    }
}