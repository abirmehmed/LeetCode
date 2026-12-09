impl Solution {
    pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
        let mut ok = vec![[false; 128]; 128];
        for m in &mappings {
            ok[m[0] as usize][m[1] as usize] = true;
        }

        let s = s.as_bytes();
        let t = sub.as_bytes();
        let (n, m) = (s.len(), t.len());

        for i in 0..=(n - m) {
            let mut good = true;
            for j in 0..m {
                let (a, b) = (t[j] as usize, s[i + j] as usize);
                if a != b && !ok[a][b] {
                    good = false;
                    break;
                }
            }
            if good {
                return true;
            }
        }
        false
    }
}