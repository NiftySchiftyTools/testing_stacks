use std::collections::HashMap;
use std::collections::hash_map::Entry;
pub struct Solution;

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut map:HashMap<i32,Vec<usize>> = HashMap::new();
        for i in 0..nums.len(){
            map.entry(nums[i]).or_default().push(i);
        }
        for i in 0..nums.len(){
            let rem = target - nums[i];
            match map.entry(rem) {
                Entry::Occupied(entry) => {
                    for &j in entry.get() {
                        if i == j {
                            continue;
                        }
                        return vec![i.try_into().unwrap(),j.try_into().unwrap()];
                    }
                }
                Entry::Vacant(_entry) => {
                    continue
                }
            }
        }
        return vec![0,1];
    }
}