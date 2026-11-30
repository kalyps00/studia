#![allow(dead_code)]
#![cfg_attr(not(test), no_main)]
fn wave(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();

    chars
        .iter()
        .enumerate()
        .filter(|(_, c)| !c.is_whitespace())
        .map(|(i, _)| {
            chars
                .iter()
                .enumerate()
                .map(|(j, &c)| {
                    if i == j {
                        c.to_ascii_uppercase()
                    } else {
                        c
                    }
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_examples() {
        let expect = ["Hello", "hEllo", "heLlo", "helLo", "hellO"];
        assert_eq!(wave("hello"), expect);
        
        let expect = ["Codewars", "cOdewars", "coDewars", "codEwars", "codeWars", "codewArs", "codewaRs", "codewarS"];
        assert_eq!(wave("codewars"), expect);
        
        let expect: [&str; 0] = [];
        assert_eq!(wave(""), expect);
        
        let expect = ["Two words", "tWo words", "twO words", "two Words", "two wOrds", "two woRds", "two worDs", "two wordS"];
        assert_eq!(wave("two words"), expect);
        
        let expect = [" Gap ", " gAp ", " gaP "];
        assert_eq!(wave(" gap "), expect);
    }
    #[test]
    fn my_test1() {
        let expect = ["Rust", "rUst", "ruSt", "rusT"];
        assert_eq!(wave("rust"), expect);
    }
    #[test]
    fn my_test2() {
        let expect = ["Kamil", "kAmil", "kaMil", "kamIl", "kamiL"];
        assert_eq!(wave("kamil"), expect);
    }
    #[test]
    fn my_test3() {
        let expect = ["A b c", "a B c", "a b C"];
        assert_eq!(wave("a b c"), expect);
    }
    #[test]
    fn my_test4() {
        let expect = ["Abcdefg", "aBcdefg", "abCdefg", "abcDefg", "abcdEfg", "abcdeFg", "abcdefG"];
        assert_eq!(wave("abcdefg"), expect);
    }
}
