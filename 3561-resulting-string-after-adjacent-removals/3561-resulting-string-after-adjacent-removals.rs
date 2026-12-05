impl Solution {
    pub fn resulting_string(s: String) -> String {
        let mut st: Vec<u8> = Vec::with_capacity(s.len());
        for &c in s.as_bytes() {
            if let Some(&top) = st.last() {
                let d = (top as i32 - c as i32).rem_euclid(26);
                if d == 1 || d == 25 {
                    st.pop();
                    continue;
                }
            }
            st.push(c);
        }
        String::from_utf8(st).unwrap()
    }
}