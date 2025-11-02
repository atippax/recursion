use crate::util::merge;

const REDUCE_TO_NEXT_NUMBER: i64 = 1;
const BASE_VALUE: i64 = 0;

fn base_case(value: i64) -> bool {
    value == BASE_VALUE
}
fn next_number(value: i64) -> i64 {
    value - REDUCE_TO_NEXT_NUMBER
}

pub fn countdown(value: i64) -> Vec<i64> {
    if base_case(value) {
        return vec![BASE_VALUE];
    }
    merge(vec![value], countdown(next_number(value)))
}
