impl Solution {
    pub fn appeal_sum(s: String) -> i64 {
        let b = s.as_bytes();
        let n = b.len() as i64;
        let mut last = [-1i64; 26];
        let mut total: i64 = 0;
        for (i, &c) in b.iter().enumerate() {
            let i = i as i64;
            let k = (c - b'a') as usize;
            total += (i - last[k]) * (n - i);
            last[k] = i;
        }
        total
    }
}