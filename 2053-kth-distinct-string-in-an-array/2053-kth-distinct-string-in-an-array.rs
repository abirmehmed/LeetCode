use std::collections::HashMap;

impl Solution {
    pub fn kth_distinct(arr: Vec<String>, k: i32) -> String {
        let mut count: HashMap<&str, i32> = HashMap::new();

        for s in &arr {
            *count.entry(s.as_str()).or_insert(0) += 1;
        }

        arr.iter()
            .filter(|s| count[s.as_str()] == 1)
            .nth(k as usize - 1)
            .cloned()
            .unwrap_or_default()
    }
}