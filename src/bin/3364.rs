use std::collections::BTreeSet;

macro_rules! input {
    ( $( ([$($x: expr),* $(,)?], $y: expr, $z: expr $(,)?) ),* $(,)?) => {
        vec![ $( (vec![$($x),*], $y,$z), )* ]
    };
}


fn minimum_sum_subarray(nums: Vec<i32>, l: i32, r: i32) -> i32 {
    let n = nums.len();
    if n < (l as usize) {
        return -1;
    }

    if n == 1 {
        return nums[0];
    }

    let mut psums = vec![0i32; n+1];
    let mut curr_min = i32::MAX;
    let mut set: BTreeSet<(i32, usize)> = BTreeSet::from([(0, 0)]);
    let l = l as usize;
    let r = r as usize;
    for (cio, val) in nums.iter().enumerate() {
        let ci = cio + 1;
        psums[ci] = psums[cio] + *val;
        let curr_in = ci.saturating_sub(l);
        let curr_out = ci.saturating_sub(r+1);
        if curr_in > 0 {
            set.insert((psums[curr_in], curr_in));
        }
        if ci > r {
            set.remove(&(psums[curr_out], curr_out));
        }
        if ci >= l {
            if let Some((prev_v, _)) = set.range(..(psums[ci], 0)).next_back()
                && psums[ci] - prev_v > 0
            {

                curr_min = curr_min.min(psums[ci] - prev_v);
            }
        }


    }
    if curr_min == i32::MAX {
        return -1;
    }
    curr_min
}

fn main() {
    let args = input![
        // ([3, -2, 1, 4], 2, 3),
        // ([-2, 2, -3, 1], 2, 3),
        // ([1, 2, 3, 4], 2, 4),
        ([25,-9], 1, 1)
    ];

    for (nums, l, r) in args {
        println!("{}", minimum_sum_subarray(nums, l, r));
    }
}