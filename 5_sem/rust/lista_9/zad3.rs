#![allow(dead_code)]
#![cfg_attr(not(test), no_main)]
fn count_duplicates(text: &str) -> u32 {
    let mut counts = std::collections::HashMap::new();
    text.to_lowercase()
        .chars()
        .for_each(|c| {
            *counts.entry(c).or_insert(0) += 1;
        });
    counts.values().filter(|&&count| count > 1).count() as u32
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_abcde() {
        assert_eq!(count_duplicates("abcde"), 0);
    }
    
    #[test]
    fn test_abcdea() {
        assert_eq!(count_duplicates("abcdea"), 1);
    }
    
    #[test]
    fn test_indivisibility() {
        assert_eq!(count_duplicates("indivisibility"), 1);
    }
    #[test]
    fn my_test1() {
        assert_eq!(count_duplicates("aaBbcdE"), 2);
    }
    #[test]
    fn my_test2() {
        assert_eq!(count_duplicates("aaaaaaaaaaab"), 1);
    }
}
