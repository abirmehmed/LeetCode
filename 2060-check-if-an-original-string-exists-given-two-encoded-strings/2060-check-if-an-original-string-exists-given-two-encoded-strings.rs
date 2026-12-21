impl Solution {
    pub fn possibly_equals(s1: String, s2: String) -> bool {
        let a = s1.as_bytes();
        let b = s2.as_bytes();
        let (n, m) = (a.len(), b.len());
        const OFF: i32 = 1000;
        // visited[i][j][diff + OFF]: state already explored (and failed)
        let mut seen = vec![vec![vec![false; 2001]; m + 1]; n + 1];

        fn dfs(
            i: usize,
            j: usize,
            diff: i32,
            a: &[u8],
            b: &[u8],
            seen: &mut Vec<Vec<Vec<bool>>>,
        ) -> bool {
            let (n, m) = (a.len(), b.len());
            if i == n && j == m {
                return diff == 0;
            }
            let idx = (diff + 1000) as usize;
            if seen[i][j][idx] {
                return false;
            }
            seen[i][j][idx] = true;

            if diff == 0 {
                // both aligned: match equal letters
                if i < n && j < m && a[i].is_ascii_lowercase() && a[i] == b[j] {
                    if dfs(i + 1, j + 1, 0, a, b, seen) {
                        return true;
                    }
                }
            }

            // consume digits in s1 (when s1 is not behind, i.e. diff >= 0 or equal handled too)
            if i < n && a[i].is_ascii_digit() && diff <= 0 {
                let mut v = 0i32;
                let mut k = i;
                while k < n && a[k].is_ascii_digit() {
                    v = v * 10 + (a[k] - b'0') as i32;
                    k += 1;
                    if dfs(k, j, diff + v, a, b, seen) {
                        return true;
                    }
                }
            }
            // consume digits in s2
            if j < m && b[j].is_ascii_digit() && diff >= 0 {
                let mut v = 0i32;
                let mut k = j;
                while k < m && b[k].is_ascii_digit() {
                    v = v * 10 + (b[k] - b'0') as i32;
                    k += 1;
                    if dfs(i, k, diff - v, a, b, seen) {
                        return true;
                    }
                }
            }
            // s1 is ahead (diff > 0): s2's letter consumes one surplus char
            if diff > 0 && j < m && b[j].is_ascii_lowercase() {
                if dfs(i, j + 1, diff - 1, a, b, seen) {
                    return true;
                }
            }
            // s2 is ahead (diff < 0): s1's letter consumes one surplus char
            if diff < 0 && i < n && a[i].is_ascii_lowercase() {
                if dfs(i + 1, j, diff + 1, a, b, seen) {
                    return true;
                }
            }
            false
        }

        dfs(0, 0, 0, a, b, &mut seen)
    }
}