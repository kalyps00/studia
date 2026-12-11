#![allow(dead_code)]
#![cfg_attr(not(test), no_main)]
fn part_list(arr: Vec<&str>) -> String {
    (1..arr.len())
        .map(|i| 
            format!("({}, {})", arr[..i]
            .join(" "), arr[i..]
            .join(" ")))
        .collect()
}
#[cfg(test)]
    mod tests {
    use super::*;

    fn dotest(arr: Vec<&str>, exp: &str) -> () {
        println!("arr: {:?}", arr);
        let ans = part_list(arr);
        println!("actual:\n{}", ans);
        println!("expect:\n{}", exp);
        println!("{}", ans == exp);
        assert_eq!(ans, exp);
        println!("{}", "-");
    }

    #[test]
    fn basis_tests() {
        dotest(vec!["I", "wish", "I", "hadn't", "come"],
                "(I, wish I hadn't come)(I wish, I hadn't come)(I wish I, hadn't come)(I wish I hadn't, come)");
        dotest(vec!["cdIw", "tzIy", "xDu", "rThG"], 
            "(cdIw, tzIy xDu rThG)(cdIw tzIy, xDu rThG)(cdIw tzIy xDu, rThG)");
        
    }
    #[test]
    fn my_test1(){
        dotest(vec!["a", "b", "c", "d", "e"], 
            "(a, b c d e)(a b, c d e)(a b c, d e)(a b c d, e)");
    }
    #[test]
    fn my_test2(){
        dotest(vec!["a", "b"], 
            "(a, b)");
    }
    #[test]
    fn my_test3(){
        dotest(vec!["a", "b", "c"], 
            "(a, b c)(a b, c)");
    }
    #[test]
    fn my_test4(){
        dotest(vec!["a", "b", "c", "d"], 
            "(a, b c d)(a b, c d)(a b c, d)");
    }
}
