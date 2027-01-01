impl Solution {
    pub fn first_bad_version(&self, n: i32) -> i32 {
        let mut low = 1;
        let mut high = n;

        while low < high {
            let mid = low + (high - low) / 2;

            if self.isBadVersion(mid) {
                high = mid; // mid may be the first bad one, so keep it
            } else {
                low = mid + 1; // mid is good, so the answer is after it
            }
        }

        low
    }
}