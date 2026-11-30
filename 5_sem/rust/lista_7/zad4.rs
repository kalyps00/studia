#![allow(dead_code)]
#![cfg_attr(not(test), no_main)]
fn encode(msg: String, n: i32) -> Vec<i32> {
    let key = n.to_string();
    msg.chars()
        .enumerate()
        .map(|(i, c)| (c as i32 - 'a' as i32 + 1) 
        + (key.as_bytes()[i % key.len()] - b'0') as i32)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_tests() {
        assert_eq!(encode("scout".to_string(), 1939), vec![20, 12, 18, 30, 21]);
        assert_eq!(encode("masterpiece".to_string(), 1939), vec![14, 10, 22, 29, 6, 27, 19, 18, 6, 12, 8]);
    }
    #[test]
    fn my_test1() {
        assert_eq!(encode("rust".to_string(), 1234), vec![19, 23, 22, 24]);
    }
    #[test]
    fn my_test2() {
        assert_eq!(encode("kamil".to_string(), 5678), vec![16, 7, 20, 17, 17]);
    }
    #[test]
    fn my_test3() {
        assert_eq!(encode("hello".to_string(), 4321), vec![12, 8, 14, 13, 19]);
    }
    #[test]
    fn my_test4() {
        assert_eq!(encode("world".to_string(), 9876), vec![32, 23, 25, 18, 13]);
    }
}