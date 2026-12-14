impl Solution {
    pub fn count_pyramids(grid: Vec<Vec<i32>>) -> i32 {
        fn count(g: &Vec<Vec<i32>>) -> i32 {
            let m = g.len();
            let n = g[0].len();
            let mut dp = vec![vec![0i32; n]; m];
            let mut total = 0;
            for i in (0..m).rev() {
                for j in 0..n {
                    if g[i][j] == 0 {
                        continue;
                    }
                    if i == m - 1 || j == 0 || j == n - 1 {
                        dp[i][j] = 1;
                    } else {
                        let mn = dp[i + 1][j - 1].min(dp[i + 1][j]).min(dp[i + 1][j + 1]);
                        dp[i][j] = 1 + mn;
                    }
                    total += dp[i][j] - 1;
                }
            }
            total
        }

        let up = count(&grid);
        let mut flipped = grid.clone();
        flipped.reverse();
        let down = count(&flipped);
        up + down
    }
}