impl Solution {
    pub fn can_make_subsequence(s: String, t: String) -> bool {
        let s = s.as_bytes();
        let t = t.as_bytes();
        let n = s.len();
        let m = t.len();
        const INF: usize = usize::MAX;

        // pre[i]: t-position right after greedily matching s[0..i]
        let mut pre = vec![INF; n + 1];
        pre[0] = 0;
        let mut p = 0usize;
        for i in 0..n {
            while p < m && t[p] != s[i] {
                p += 1;
            }
            if p == m {
                break;
            }
            p += 1;
            pre[i + 1] = p;
        }
        if pre[n] != INF {
            return true;
        }

        // suf[i]: largest start in t such that s[i..] fits in t[suf[i]..]; use i64, -1 = impossible
        let mut suf = vec![-1i64; n + 1];
        suf[n] = m as i64;
        let mut q = m as i64; // exclusive end boundary
        for i in (0..n).rev() {
            q -= 1;
            while q >= 0 && t[q as usize] != s[i] {
                q -= 1;
            }
            if q < 0 {
                break;
            }
            suf[i] = q;
        }

        for i in 0..n {
            if pre[i] != INF && suf[i + 1] != -1 && (pre[i] as i64) < suf[i + 1] {
                return true;
            }
        }
        false
    }
}