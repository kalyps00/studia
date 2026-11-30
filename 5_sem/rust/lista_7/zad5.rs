#![allow(dead_code)]
#![cfg_attr(not(test), no_main)]
fn accum(s: &str) -> String {
    s.chars()
        .enumerate()
        .map(|(i, c)| {
            format!(
                "{}{}",
                c.to_ascii_uppercase(),
                c.to_ascii_lowercase().to_string().repeat(i)
            )
        })
        .collect::<Vec<String>>()
        .join("-")
}

// Rust test example:
// TODO: replace with your own tests (TDD), these are just how-to examples.
// See: https://doc.rust-lang.org/book/testing.html

#[test]
fn basic_tests() {
  assert_eq!(accum("ZpglnRxqenU"), "Z-Pp-Ggg-Llll-Nnnnn-Rrrrrr-Xxxxxxx-Qqqqqqqq-Eeeeeeeee-Nnnnnnnnnn-Uuuuuuuuuuu");
  assert_eq!(accum("NyffsGeyylB"), "N-Yy-Fff-Ffff-Sssss-Gggggg-Eeeeeee-Yyyyyyyy-Yyyyyyyyy-Llllllllll-Bbbbbbbbbbb");
  assert_eq!(accum("MjtkuBovqrU"), "M-Jj-Ttt-Kkkk-Uuuuu-Bbbbbb-Ooooooo-Vvvvvvvv-Qqqqqqqqq-Rrrrrrrrrr-Uuuuuuuuuuu");
  assert_eq!(accum("EvidjUnokmM"), "E-Vv-Iii-Dddd-Jjjjj-Uuuuuu-Nnnnnnn-Oooooooo-Kkkkkkkkk-Mmmmmmmmmm-Mmmmmmmmmmm");
  assert_eq!(accum("HbideVbxncC"), "H-Bb-Iii-Dddd-Eeeee-Vvvvvv-Bbbbbbb-Xxxxxxxx-Nnnnnnnnn-Cccccccccc-Ccccccccccc");
}
#[test]
fn my_test1() {
  assert_eq!(accum("Rust"), "R-Uu-Sss-Tttt");
}
#[test]
fn my_test2() {
  assert_eq!(accum("Kamil"), "K-Aa-Mmm-Iiii-Lllll");
}
#[test]
fn my_test3() {
  assert_eq!(accum("Abc"), "A-Bb-Ccc");
}
#[test]
fn my_test4() {
  assert_eq!(accum(""), "");
}