use crate::{extract_number::extract_to_number, summations::summary_list::summation_list};
pub fn sum_with_digit(digit: i64) -> i64 {
    let numbers = extract_to_number(digit);
    let summarize = summation_list(&numbers);
    summarize
}
