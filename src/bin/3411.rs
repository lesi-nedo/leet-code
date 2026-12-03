use std::collections::HashMap;

fn gcd(mut a: i32, mut b:i32) -> i32 {
    while b != 1 {
        let temp = b;
        b = a.rem_euclid(b);
        a = temp;
    }
    a
}

fn lcm(a: i32, b:i32) -> i32 {
    (a*b).abs()/gcd(a,b)
}
fn apply<F> (nums: &Vec<i32>, mask: &mut Vec<i32>, f: F)
where
    F: Fn(i32, i32) -> i32
{
    for mask in 1..mask.len() {
        
    }

}
fn max_length(nums: Vec<i32>) -> i32 {
    let mut count = [0; 11];
    let mut mask = [0; 1024];
    for i in 0..1024 {
        let mut curr_lcm 
    }
}
fn main() {
}