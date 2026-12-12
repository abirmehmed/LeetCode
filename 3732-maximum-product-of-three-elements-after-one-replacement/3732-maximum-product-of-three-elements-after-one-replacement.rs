impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let mut a1: i64 = 0; // largest abs
        let mut a2: i64 = 0; // second largest abs
        for &x in &nums {
            let v = (x as i64).abs();
            if v > a1 {
                a2 = a1;
                a1 = v;
            } else if v > a2 {
                a2 = v;
            }
        }
        a1 * a2 * 100_000
    }
}