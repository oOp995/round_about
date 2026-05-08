use round_about::*;
use std::num::ParseIntError;
fn main() {
    let operation = "37".parse::<i32>();
    let _ = dbg_result!(&operation);
    let _: Result<i32, ParseIntError> = dbg_result!(operation);
}
