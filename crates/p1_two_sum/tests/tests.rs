use solution::Solution;


macro_rules! two_sum_test {
    ($name:ident, $nums:expr, $target:expr, $expected:expr) => {
        #[test]
        fn $name() {
            let actual = Solution::two_sum($nums, $target);
            assert!(actual == $expected, "Failed for input: {:?}, Expected: {:?}, Actual: {:?}", ($nums, $target), $expected, actual);
        }
    }
}


#[cfg(test)]
mod tests {
    use super::Solution;
    two_sum_test!(case_1,vec![3, 2, 4], 6, vec![1, 2]);
    two_sum_test!(case_2,vec![3, 3], 6, vec![0, 1]);
    two_sum_test!(case_3,(1..=100).collect::<Vec<i32>>(), 199, vec![98, 99]);
    two_sum_test!(case_4,(1..=1000).collect::<Vec<i32>>(), 1999, vec![998, 999]);
    two_sum_test!(case_5,(1..=10000).collect::<Vec<i32>>(), 19999, vec![9998, 9999]);
}