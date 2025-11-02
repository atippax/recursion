const BASE_VALUE: i64 = 1;
const REDUCE_VALUE: i64 = 1;
const BASE_LEVEL: i64 = 1;
fn inner_factorial(value: i64) -> i64 {
    value - REDUCE_VALUE
}
fn is_base_case(value: i64) -> bool {
    value == BASE_LEVEL
}
pub fn factorial(value: i64) -> i64 {
    if is_base_case(value) {
        return BASE_VALUE;
    }
    value * factorial(inner_factorial(value))
}
