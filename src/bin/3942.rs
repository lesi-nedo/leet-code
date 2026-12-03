
fn min_op(nums: &[i32]) -> i32 {
    let n = nums.len();
    if n <= 1 {
        return 0;
    }

    let mut k = 0usize;
    let mut is_ascending = true;
    let mut is_descending = true;
    for i in 0..n {
        if nums[i] < nums[k] {
            k = i;
        }

        let next = nums[(i + 1) % n];
        let curr = nums[i];
        is_ascending = (curr + 1) % (n as i32) == next;
        is_descending = (curr - 1 + n as i32) % (n as i32) == next;

        if !is_ascending && !is_descending {
            return -1;
        }
    }
    if is_ascending && is_descending {
        return k.min(1) as i32;
    }
    if is_ascending {
        return k.min(2 + n.saturating_sub(k)) as i32;
    }
    (k+2).min(n.saturating_sub(k)) as i32
}

fn main() {
    let arrs = [
        [1,2,0],
        // vec![0,2,1],
        // vec![1,0,2],
        // vec![2,0,1,3],
        // vec![0,1],
        // vec![1,0]
    ];

    for arr in arrs {
        println!("{}", min_op(&arr))
    }
}