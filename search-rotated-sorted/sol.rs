pub struct Solution;

impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        let mut min_ind = 0;
        let mut max_ind = nums.len() - 1;
        while min_ind <= max_ind {
            let mid = min_ind + (max_ind - min_ind) / 2;
            if nums[mid] == target {
                return mid as i32;
            }

            // Check if left is sorted
            if nums[min_ind] <= nums[mid] {
                if nums[mid] > target && nums[min_ind] <= target {
                    // Target not in sorted left
                    // And there is a rotation
                    max_ind = mid - 1;
                }
                else {
                    // Regular binary search
                    min_ind = mid + 1;
                }
            }
            // Left is not sorted. Right is sorted or sorting starts on the next index.
            else {
                if nums[mid] < target && nums[max_ind] >= target {
                    min_ind = mid + 1;
                }
                else {
                    max_ind = mid - 1;
                }
            }
        }

        return -1;
    }
}
