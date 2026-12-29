impl Solution {
    pub fn max_profit(n: i32, edges: Vec<Vec<i32>>, score: Vec<i32>) -> i32 {
        let n = n as usize;
        let mut need = vec![0usize; n];

        for e in edges {
            need[e[1] as usize] |= 1 << e[0];
        }

        let full = (1usize << n) - 1;
        let mut dp = vec![-1i32; full + 1];
        dp[0] = 0;

        for mask in 0..full {
            if dp[mask] < 0 {
                continue;
            }

            let pos = mask.count_ones() as i32 + 1;
            let mut rest = full ^ mask;

            while rest > 0 {
                let v = rest.trailing_zeros() as usize;
                rest &= rest - 1;

                if need[v] & mask == need[v] {
                    let next = mask | (1 << v);
                    dp[next] = dp[next].max(dp[mask] + score[v] * pos);
                }
            }
        }

        dp[full]
    }
}