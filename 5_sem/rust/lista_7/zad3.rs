#![allow(dead_code)]
#![cfg_attr(not(test), no_main)]
fn bouncing_ball(h: f64,  bounce: f64,  window: f64) -> i32 {
    if h <= 0.0 || bounce <= 0.0 || bounce >= 1.0 || window >= h {
        return -1;
    }
    
    let mut height = h * bounce;
    let mut seen = 1;
    while height > window {
        seen += 2;
        height *= bounce;
    }

    seen
}

fn testequal(h: f64,  bounce: f64,  window: f64, exp: i32) -> () {
    assert_eq!(bouncing_ball(h, bounce, window), exp)
}

#[test]
fn tests_bouncing_ball() {

    testequal(3.0, 0.66, 1.5, 3);
    testequal(30.0, 0.66, 1.5, 15);
    testequal(40.0, 0.4, 10.0, 3);
    testequal(10.0, 0.6, 10.0, -1);
  
}
#[test]
fn my_test1() {
    testequal(5.0, -2.0, 1.0, -1);
}
#[test]
fn my_test2() {
    testequal(20.0, 0.8, 5.0, 13);
}   
#[test]
fn my_test3() {
    testequal(15.0, 0.7, 2.0, 11);
}
#[test]
fn my_test4() {
    testequal(-1.0, 0.9, 3.0, -1);
}