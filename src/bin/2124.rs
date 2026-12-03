
macro_rules! strings {
    ($($x: expr),* $(,)?) => {
        vec![$( String::from($x) ),*]
    };
}

fn check_strings(s: String) -> bool {
    let mut b_appeared = false;
    let result = true;

    for char in s.chars() {
        if char == 'b' {
            b_appeared = true;
        }

        if char == 'a' && b_appeared {
            return false;
        }

    }

    result
}

fn main() {
    let input = strings![
        "aaabbb",
        "abab",
        "bbb"
    ];

    for a in input {
        println!("{}", check_strings(a));
    }
}