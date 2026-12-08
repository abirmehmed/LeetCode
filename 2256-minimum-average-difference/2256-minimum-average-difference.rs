impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let total: i64 = nums.iter().map(|&x| x as i64).sum();

        let mut prefix: i64 = 0;
        let mut best_diff = i64::MAX;
        let mut best_idx = 0usize;

        for i in 0..n {
            prefix += nums[i] as i64;
            let left = prefix / (i as i64 + 1);
            let right_cnt = (n - i - 1) as i64;
            let right = if right_cnt == 0 { 0 } else { (total - prefix) / right_cnt };
            let diff = (left - right).abs();
            if diff < best_diff {
                best_diff = diff;
                best_idx = i;
            }
        }

        best_idx as i32
    }
}