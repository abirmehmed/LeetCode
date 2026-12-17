impl Solution {
    pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let a: Vec<i64> = nums.iter().map(|&x| x as i64).collect();

        let mut l = vec![1usize; n];
        let mut r = vec![1usize; n];
        l[1] = 2;
        for i in 2..n {
            l[i] = if a[i] - a[i - 1] == a[i - 1] - a[i - 2] { l[i - 1] + 1 } else { 2 };
        }
        r[n - 2] = 2;
        for i in (0..n - 2).rev() {
            r[i] = if a[i + 1] - a[i] == a[i + 2] - a[i + 1] { r[i + 1] + 1 } else { 2 };
        }

        let mut best = 0usize;
        for i in 0..n {
            best = best.max(l[i]);
            if i > 0 {
                best = best.max(l[i - 1] + 1);
            }
            if i + 1 < n {
                best = best.max(r[i + 1] + 1);
            }
            if i > 0 && i + 1 < n {
                let diff = a[i + 1] - a[i - 1];
                if diff % 2 == 0 {
                    let d = diff / 2;
                    let left = if l[i - 1] >= 2 && a[i - 1] - a[i - 2] == d { l[i - 1] } else { 1 };
                    let right = if r[i + 1] >= 2 && a[i + 2] - a[i + 1] == d { r[i + 1] } else { 1 };
                    best = best.max(left + 1 + right);
                }
            }
        }

        best.min(n) as i32
    }
}