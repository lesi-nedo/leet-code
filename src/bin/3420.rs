use std::collections::VecDeque;


macro_rules! input {
    ( $(([$($x: expr),* $(,)?], $y: expr)),* $(,)? ) => {
        vec![ $( (vec![$($x),*], $y), )* ]
    };
}

fn counting_non_decreasing_subarray(nums: Vec<i32>, k: i32) -> i64 {
    let n = nums.len();
    let k = k as i64;
    if n == 1 {
        return 1;
    }

    if n == 2 {
        let r = (nums[0] - nums[1]).max(0) as i64;
        if r <= k {
            return 3
        }
        return 2;
    }
    let mut r = n.saturating_sub(1);
    let mut q: VecDeque<(i32, i64)> = VecDeque::from([(nums[r], 1)]);
    let mut l = r;
    let mut cost = 0i64;
    let mut res = 1i64;

    loop {

        l = l.saturating_sub(1);

        let mut gs = 1i64;
        let g = nums[l];
        while let Some(&(trg, _)) = q.front() {
            if g >= trg {
                let (trg, count) = q.pop_front().unwrap();
                cost += (g-trg) as i64 * count;
                gs += count;
            } else {
                break;
            }
        }
        q.push_front((g, gs));

        if cost > k {
            while cost > k {
                let (trg, count) = q.back_mut().unwrap();
                cost -= (*trg - nums[r]) as i64;
                *count -= 1;
                r -= 1;
                if *count == 0 {
                    q.pop_back().unwrap();
                }
                if l == r {
                    cost = 0;
                }
            }
        }
        res += (r-l + 1) as i64;
        if l == 0 {
            break;
        }

    }


    res
}

fn main() {
    let tuples = input![
        ([6,3,1,2,4,4], 7),
        ([6,3,1,3,6], 4),
        ([1000000000,1,999999999,2,1000000000,3,999999998,4,1000000000,5,1,1,1,1,1,2,2,2,2,2,1000000000,1000000000,1,1,999999999,999999999,2,2,1000000000,1,500000000,1,500000000,1,500000000,1,500000000,1,500000000,1,10,9,8,7,6,5,4,3,2,1,999999990,999999991,999999992,999999993,999999994,999999995,999999996,999999997,999999998,999999999,1000000000,1,1,1,1,1,1,1,1,1,3,3,2,2,1,1,1000000000,999999999,1,1000000000], 1000000000),
        ([1,2,3], 0)
    ];

    for (arr, k) in tuples {
        println!("{}", counting_non_decreasing_subarray(arr, k));
    }
}