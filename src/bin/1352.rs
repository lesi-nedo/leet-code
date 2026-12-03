
struct ProductOfNumbers {
    prefix: Vec<i32>,
}


/**
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl ProductOfNumbers {

    fn new() -> Self {
        Self {
            prefix: Vec::from([1]),
        }
    }

    fn add(&mut self, num: i32) {
        if num == 0 {
            self.prefix.truncate(1);
        } else {
            self.prefix.push(self.prefix[self.prefix.len()-1]*num);
        }
    }

    fn get_product(&self, k: i32) -> i32 {
        let k = k as usize;
        let last_el = self.prefix.len() - 1;
        if k > last_el {
            return 0;
        }
        self.prefix[last_el]/self.prefix[last_el.saturating_sub(k)]
    }
}



fn main() {
    
}