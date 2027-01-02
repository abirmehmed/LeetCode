impl Solution {
    pub fn second_highest(s: String) -> i32 {
        let mut first = -1;
        let mut second = -1;

        for c in s.chars() {
            if let Some(d) = c.to_digit(10) {
                let d = d as i32;

                if d > first {
                    second = first; // old largest moves down
                    first = d;
                } else if d > second && d < first {
                    second = d;
                }
            }
        }

        second
    }
}