impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let n = nums.len();
        let a: Vec<i64> = nums.iter().map(|&x| x as i64).collect();

        // Sum of subarray maxima (if is_max) or minima (otherwise)
        fn contrib(a: &Vec<i64>, is_max: bool) -> i64 {
            let n = a.len();
            // "better" means a[x] should block the span of a[i]
            let worse = |x: i64, y: i64| if is_max { x < y } else { x > y };

            let mut left = vec![0i64; n]; // distance to previous element that is not worse (strict)
            let mut right = vec![0i64; n]; // distance to next element that is strictly better

            let mut st: Vec<usize> = Vec::new();
            for i in 0..n {
                // pop elements strictly worse than a[i]; keep equal ones as blockers on the left
                while let Some(&t) = st.last() {
                    if worse(a[t], a[i]) {
                        st.pop();
                    } else {
                        break;
                    }
                }
                left[i] = match st.last() {
                    Some(&t) => (i - t) as i64,
                    None => (i + 1) as i64,
                };
                st.push(i);
            }

            st.clear();
            for i in (0..n).rev() {
                // pop elements worse than or equal to a[i]
                while let Some(&t) = st.last() {
                    if worse(a[t], a[i]) || a[t] == a[i] {
                        st.pop();
                    } else {
                        break;
                    }
                }
                right[i] = match st.last() {
                    Some(&t) => (t - i) as i64,
                    None => (n - i) as i64,
                };
                st.push(i);
            }

            let mut sum = 0i64;
            for i in 0..n {
                sum += a[i] * left[i] * right[i];
            }
            sum
        }

        let _ = n;
        contrib(&a, true) - contrib(&a, false)
    }
}