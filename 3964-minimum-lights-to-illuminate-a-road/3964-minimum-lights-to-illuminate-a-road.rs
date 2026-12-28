impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let n = lights.len();
        let mut diff = vec![0i32; n + 1];

        for (i, &v) in lights.iter().enumerate() {
            if v > 0 {
                let v = v as usize;
                diff[i.saturating_sub(v)] += 1;
                diff[(i + v + 1).min(n)] -= 1;
            }
        }

        let (mut cover, mut dark, mut ans) = (0, 0, 0);

        for i in 0..n {
            cover += diff[i];
            if cover == 0 {
                dark += 1;
            } else {
                ans += (dark + 2) / 3;
                dark = 0;
            }
        }

        ans + (dark + 2) / 3
    }
}