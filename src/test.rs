use crate::{
    countdown::countdown,
    factorial::factorial,
    fibonacci::fibonacci,
    math_power::math_power,
    maximum::maximum,
    solve_hanoi_tower::{HanoiTower, solve_hanoi_tower},
    summations::{sum_with_digit::sum_with_digit, summary_list::summation_list},
};
pub fn test_count_down() {
    let test_case = 10;
    let expect = vec![10_i64, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0];
    let result = countdown(test_case);
    assert_eq!(
        expect, result,
        "we are testing a countdown function given {} expect {:?} ",
        test_case, expect
    );
}
pub fn test_sum_digit() {
    let number = 12345678_i64;
    let expect = 36;
    let result = sum_with_digit(number);
    assert_eq!(
        expect, result,
        "we are testing a sum with digit {} expect {}",
        number, expect
    );
}
pub fn test_factorial() {
    let value = 5;
    let expect = 120;
    let result = factorial(value);
    assert_eq!(
        expect, result,
        "we are testing a factorial {} expect {}",
        value, expect
    );
}
pub fn test_summary_list() {
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8];
    let expect = 36;
    let result = summation_list(&numbers);
    assert_eq!(
        expect, result,
        "we are testing a summary list {:?} expect {}",
        numbers, expect
    );
}
pub fn test_math_power() {
    let base = 2;
    let power = 3;
    let expext = 8;
    let result = math_power(base, power);
    assert_eq!(
        expext, result,
        "we are testing a math power {} ^ {} expect {} ",
        base, power, expext
    );
}
pub fn test_fibonacci() {
    let case = 4;
    let expect = 5;
    let result = fibonacci(case);
    assert_eq!(
        expect, result,
        "we are testing a fibonacci {} expect {}",
        case, expect
    );
}
pub fn test_maximum() {
    let numbers = vec![1_i64, 5, 4, 3, 7, 6];
    let expect = 7;
    let result = maximum(&numbers);
    assert_eq!(
        expect, result,
        "we are testing a maximum {:?} expect {}",
        numbers, expect
    );
}
pub fn test_hanoi_tower() {
    let hanoi_tower = HanoiTower::new(2_i64);
    let result = solve_hanoi_tower(&hanoi_tower);
    println!("{:?} \n {:?}", hanoi_tower, result);
}
