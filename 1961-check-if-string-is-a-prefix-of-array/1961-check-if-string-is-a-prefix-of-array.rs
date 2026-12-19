impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let mut pos = 0usize;
        for w in &words {
            if s[pos..].starts_with(w.as_str()) {
                pos += w.len();
                if pos == s.len() {
                    return true;
                }
            } else {
                return false;
            }
        }
        false
    }
}