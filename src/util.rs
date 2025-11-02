pub fn merge<T>(first: Vec<T>, second: Vec<T>) -> Vec<T> {
    first.into_iter().chain(second.into_iter()).collect()
}
pub fn get_first_element<T: Clone>(values: &Vec<T>) -> T {
    values.first().unwrap().clone()
}
pub fn rest_values<T: Clone>(values: &Vec<T>) -> Vec<T> {
    values[1..].to_vec()
}
pub fn rest_values_without_last<T: Clone>(values: &Vec<T>) -> Vec<T> {
    values[..values.len() - 1].to_vec()
}
pub fn get_last_element<T: Clone>(values: &Vec<T>) -> T {
    values.last().unwrap().clone()
}
