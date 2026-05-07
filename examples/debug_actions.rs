
use round_about::*;
use std::num::ParseIntError;
fn main() {
    let process = "37s".parse::<i32>();
    //evaluate process
    //print debug
    //take action based on pre-defined `Fn(T)->U`
    let fini: (Result<i32, ParseIntError>, i32) = dbg_result!(process, ok_action, error_action);

    //extra sugar
    //re-use the returned value from your branches functions
    match fini.1 {
        1 => {
            println!("moved through ok action")
        }
        0 => {
            println!("moved through error action")
        }
        _ => {
            unreachable!()
        }
    }
    /*
    if let 1=fini.1{
        // ...
    }
    if let 0=fini.1{
        //..
    }
    */

    
    //super-extra sugar
    let option = round_about!(fini.0 => Option);
    assert_eq!(option, None);
}
fn ok_action() -> i32 {
    println!("Ok Action branch");
    1
}
fn error_action() -> i32 {
    println!("Error Action branch");
    0
}
