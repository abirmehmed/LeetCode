impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let mut l = vec![1usize; n];
        let mut r = vec![1usize; n];
        for i in 1..n {
            if nums[i - 1] <= nums[i] {
                l[i] = l[i - 1] + 1;
            }
        }
        for i in (0..n - 1).rev() {
            if nums[i] <= nums[i + 1] {
                r[i] = r[i + 1] + 1;
            }
        }

        let mut best = 1usize;
        for i in 0..n {
            best = best.max(l[i]).max(r[i]);
            if i > 0 {
                best = best.max(l[i - 1] + 1);
            }
            if i + 1 < n {
                best = best.max(r[i + 1] + 1);
            }
            if i > 0 && i + 1 < n && nums[i - 1] <= nums[i + 1] {
                best = best.max(l[i - 1] + 1 + r[i + 1]);
            }
        }

        best.min(n) as i32
    }
}