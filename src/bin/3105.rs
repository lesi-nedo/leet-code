macro_rules! matrix {
    ( $([$($x: expr),* $(,)?]),* $(,)? ) => {
        vec![$(vec![$($x),*]),*]
    };
}

fn longest_monotonic_subarray(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    if n < 2 {
        return 1;
    }
    let mut sd = (nums[0] > nums[1] ) as i32 * 2;
    let mut si = (nums[0] < nums[1]) as i32 * 2;
    let mut max = si.max(sd).max(1);

    for i in 2..n  {
        if nums[i-1] < nums[i] {
            si += 1;
            max = max.max(si);
        } else {
            si = 1;
        }

        if nums[i-1] > nums[i] {
            sd += 1;
            max = max.max(sd);
        } else {
            sd = 1;
        }
    }
    max
}

fn main() {
    let input = matrix![
        [1,4,3,3,2],
        [3,3,3,3],
        [3,2,1],
    ];

    for arr in input {
        println!("{}", longest_monotonic_subarray(arr));
    }
}