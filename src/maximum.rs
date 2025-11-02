use crate::util::{get_first_element, rest_values};
const LAST_INDEX: usize = 1;
fn is_last_element(numbers: &Vec<i64>) -> bool {
    numbers.len() == LAST_INDEX
}
fn is_greater_than(first: i64, second: i64) -> bool {
    first > second
}
fn get_greater_than(first: i64, second: i64) -> i64 {
    if is_greater_than(first, second) {
        first
    } else {
        second
    }
}
pub fn maximum(numbers: &Vec<i64>) -> i64 {
    let first_element = get_first_element(numbers);
    if is_last_element(numbers) {
        return first_element;
    }
    let second_element = maximum(&rest_values(numbers));
    get_greater_than(first_element, second_element)
}
