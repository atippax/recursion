use std::ops::Add;

const BASE_WORD_LENGHT: usize = 1;
fn is_base_case(word: &String) -> bool {
    word.len() == BASE_WORD_LENGHT
}
fn get_first_string(word: &String) -> String {
    let first_char = word.chars().next();
    match first_char {
        Some(c) => c.to_string(),
        None => String::from(""),
    }
}
pub fn extract_string(word: &String) -> String {
    if is_base_case(word) {
        return word.clone();
    }
    let first_word = get_first_string(word);
    let another_extract = extract_string(word);
    let extracted = first_word.to_string().add(another_extract.as_str());
    extracted
}
