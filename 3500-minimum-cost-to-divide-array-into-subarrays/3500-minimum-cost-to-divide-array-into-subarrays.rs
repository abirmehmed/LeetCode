impl Solution {
    pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
        let n = nums.len();
        let k = k as i64;
        let mut p = vec![0i64; n + 1];
        let mut c = vec![0i64; n + 1];
        for i in 0..n {
            p[i + 1] = p[i] + nums[i] as i64;
            c[i + 1] = c[i] + cost[i] as i64;
        }

        let mut f = vec![i64::MAX; n + 1];
        f[0] = 0;
        for i in 1..=n {
            for j in 0..i {
                let v = f[j] + p[i] * (c[i] - c[j]) + k * (c[n] - c[j]);
                if v < f[i] {
                    f[i] = v;
                }
            }
        }
        f[n]
    }
}