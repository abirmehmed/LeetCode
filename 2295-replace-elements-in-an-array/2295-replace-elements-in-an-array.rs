use std::collections::HashMap;

impl Solution {
    pub fn array_change(nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut nums = nums;
        let mut pos: HashMap<i32, usize> = HashMap::with_capacity(nums.len());
        for (i, &v) in nums.iter().enumerate() {
            pos.insert(v, i);
        }

        for op in &operations {
            let (old, new) = (op[0], op[1]);
            if let Some(i) = pos.remove(&old) {
                nums[i] = new;
                pos.insert(new, i);
            }
        }

        nums
    }
}