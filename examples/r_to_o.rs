use round_about::round_about;
use std::num::ParseIntError;
fn main() {
    let result: Result<i32, ParseIntError> = "32".parse::<i32>();
    let option: Option<i32> = round_about!(result => Option);
    if let Some(value) = option {
        assert_eq!(value, 32);
        //..
    }
}
