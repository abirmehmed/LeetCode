impl Solution {
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        fn gcd(a: i128, b: i128) -> i128 {
            if b == 0 { a } else { gcd(b, a % b) }
        }
        fn lcm(a: i128, b: i128) -> i128 {
            a / gcd(a, b) * b
        }

        let (a, b, c) = (a as i128, b as i128, c as i128);
        let ab = lcm(a, b);
        let ac = lcm(a, c);
        let bc = lcm(b, c);
        let abc = lcm(ab, c);

        let count = |x: i128| -> i128 {
            x / a + x / b + x / c - x / ab - x / ac - x / bc + x / abc
        };

        let n = n as i128;
        let (mut lo, mut hi): (i128, i128) = (1, 2_000_000_000);
        while lo < hi {
            let mid = (lo + hi) / 2;
            if count(mid) >= n {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        lo as i32
    }
}