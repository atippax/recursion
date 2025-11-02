use crate::{math_power::math_power, util::merge};

const IS_LAST_DIGIT: i64 = 1;

pub fn extract_to_number(digit: i64) -> Vec<i64> {
    if is_last_digit(digit) {
        return vec![digit];
    }
    let first_digit = get_first_digit(digit);
    let rest_digit = get_rest_digit(digit);
    merge(vec![first_digit], extract_to_number(rest_digit))
}
fn is_last_digit(value: i64) -> bool {
    get_lenght(value) == IS_LAST_DIGIT
}

fn get_lenght(value: i64) -> i64 {
    value.to_string().len() as i64
}

const REDUCE_DIGIT: i64 = 1;
fn get_index_power(value: i64) -> i64 {
    get_lenght(value) - REDUCE_DIGIT
}
const BASE_NUMBER_USE_TO_EXTRACT_DIGIT: i64 = 10;

fn get_mod_value(value: i64) -> i64 {
    math_power(BASE_NUMBER_USE_TO_EXTRACT_DIGIT, get_index_power(value))
}
fn get_first_digit(digit: i64) -> i64 {
    digit / get_mod_value(digit)
}
fn get_rest_digit(digit: i64) -> i64 {
    digit % get_mod_value(digit)
}
