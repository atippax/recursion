use crate::util::{get_first_element, rest_values};

const EMPTY_LIST: usize = 0;
fn is_base_case(values: &Vec<i64>) -> bool {
    values.len() == EMPTY_LIST
}

pub fn summation_list(values: &Vec<i64>) -> i64 {
    if is_base_case(&values) {
        return 0_i64;
    }
    let first_number = get_first_element(values);
    let rest_list = rest_values(values);
    first_number + summation_list(&rest_list)
}
