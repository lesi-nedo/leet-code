macro_rules! matrix {
    ($( ( [$($x: expr),* $(,)?], $y: expr ) ),* $(,)?) => {
        vec![$( (vec![$($x),*], $y) ),*]
    };
}

fn climbing_stairs(n: i32, costs: &Vec<i32>) -> i32 {
    let n = n as usize;
    let mut dp = vec![0; n+1];
    for j in 1..=n {
        dp[j] = costs[j.saturating_sub(1)] + (dp[j.saturating_sub(1)]+1).min(dp[j.saturating_sub(2)]+4).min(dp[j.saturating_sub(3)]+9)
    }
    dp[n]
}


fn main() {
    let input = matrix![
        ([1,2,3,4], 4),
        ([5,1,6,2], 4),
        ([9,8,3], 3),
    ];

    for (arr, n) in input {
        println!("{}", climbing_stairs(n, &arr));
    }
}