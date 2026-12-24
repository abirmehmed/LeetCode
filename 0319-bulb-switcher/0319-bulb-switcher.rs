impl Solution {
    pub fn bulb_switch(n: i32) -> i32 {
        let n = n as i64;
        let mut r = (n as f64).sqrt() as i64;
        while r * r > n {
            r -= 1;
        }
        while (r + 1) * (r + 1) <= n {
            r += 1;
        }
        r as i32
    }
}