impl Solution {
    pub fn minimum_buckets(hamsters: String) -> i32 {
        let mut b: Vec<u8> = hamsters.into_bytes();
        let n = b.len();
        let mut count = 0;

        for i in 0..n {
            if b[i] != b'H' {
                continue;
            }
            // already fed by a bucket on the left
            if i > 0 && b[i - 1] == b'B' {
                continue;
            }
            // prefer placing on the right
            if i + 1 < n && b[i + 1] == b'.' {
                b[i + 1] = b'B';
                count += 1;
            } else if i > 0 && b[i - 1] == b'.' {
                b[i - 1] = b'B';
                count += 1;
            } else {
                return -1;
            }
        }

        count
    }
}