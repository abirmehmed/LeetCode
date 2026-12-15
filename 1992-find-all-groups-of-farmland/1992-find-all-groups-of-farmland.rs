impl Solution {
    pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let m = land.len();
        let n = land[0].len();
        let mut res: Vec<Vec<i32>> = Vec::new();

        for i in 0..m {
            for j in 0..n {
                if land[i][j] != 1 {
                    continue;
                }
                // top-left corner: no farmland above or to the left
                if i > 0 && land[i - 1][j] == 1 {
                    continue;
                }
                if j > 0 && land[i][j - 1] == 1 {
                    continue;
                }

                let mut r2 = i;
                while r2 + 1 < m && land[r2 + 1][j] == 1 {
                    r2 += 1;
                }
                let mut c2 = j;
                while c2 + 1 < n && land[i][c2 + 1] == 1 {
                    c2 += 1;
                }

                res.push(vec![i as i32, j as i32, r2 as i32, c2 as i32]);
            }
        }

        res
    }
}