const BASE_VALUE: i64 = 1;
fn is_base_case(value: i64) -> bool {
    value <= BASE_VALUE
}
pub fn fibonacci(value: i64) -> i64 {
    if is_base_case(value) {
        return BASE_VALUE;
    }
    fibonacci(value - 1) + fibonacci(value - 2)
}
