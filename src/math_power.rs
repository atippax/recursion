const BASE_POWER: i64 = 1;
fn is_base_power(value: i64) -> bool {
    value == BASE_POWER
}
fn next_power(value: i64) -> i64 {
    value - 1
}
pub fn math_power(value: i64, power_value: i64) -> i64 {
    if is_base_power(power_value) {
        return value * power_value;
    }
    value * math_power(value, next_power(power_value))
}
