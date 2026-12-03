macro_rules! matrix {
    ( $([$($x: expr),* $(,)?]),* $(,)? ) => {
        vec![$(vec![$($x),*]),*]
    };
}

fn num_of_subarrays(arr: Vec<i32>) -> i32 {
    let m = 10i32.pow(9) + 7;
    let mut res = 0;

    let mut counts = [1, 0];
    let mut sum = 0i64;

    for el in arr {
        sum += el as i64;
        let c_m = sum.rem_euclid(2) as usize;
        res = (res+counts[c_m ^ 1]) % m;
        counts[c_m] += 1;
    }

    res

}

fn main() {
    let input = matrix![
        [1,2,3,4,5,6,7],
        [1,3,5],
        [2,4,6]
    ];

    for a in input {
        println!("{}", num_of_subarrays(a));
    }
}