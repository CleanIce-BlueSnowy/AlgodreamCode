fn main() {
    let nums: Vec<i32> = (1..=100).collect();
    println!("Teacher Answer: {ans1}, Gauss Answer: {ans2}.", ans1 = teacher(&nums), ans2 = gauss(&nums));
}

fn teacher(nums: &[i32]) -> i32 {
    let mut res = 0;
    for num in nums {
        res += num;
    }
    res
}

fn gauss(nums: &[i32]) -> i32 {
    let first = nums[0];
    let last = nums[nums.len() - 1];
    (first + last) * (nums.len() as i32) / 2
}
