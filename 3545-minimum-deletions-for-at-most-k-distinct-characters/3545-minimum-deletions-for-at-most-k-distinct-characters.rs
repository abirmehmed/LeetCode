impl Solution {
    pub fn min_deletion(s: String, k: i32) -> i32 {
        let mut cnt = [0i32; 26];
        for &c in s.as_bytes() {
            cnt[(c - b'a') as usize] += 1;
        }

        let mut freq: Vec<i32> = cnt.iter().copied().filter(|&x| x > 0).collect();
        freq.sort_unstable_by(|a, b| b.cmp(a)); // descending

        let k = k as usize;
        if freq.len() <= k {
            return 0;
        }
        freq[k..].iter().sum()
    }
}