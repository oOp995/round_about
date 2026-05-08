///`dbg_result!` the fastest way ever to debug a result
/// # Usage
/// - normal debug
/// ```rust
/// use round_about::*;
/// let process="37".parse::<i32>();
/// dbg_result!(&process);
/// assert_eq!(process,Ok(37));
/// ```
///
/// - debug with actions
/// ```rust
/// use round_about::*;
///use std::num::ParseIntError;
///fn main() {
///    let process = "37s".parse::<i32>();
///    //evaluate process
///    //print debug
///    //take action based on pre-defined `Fn(T)->U`
///    let fini: (Result<i32, ParseIntError>, i32) = dbg_result!(process, ok_action, error_action);
///    assert_eq!(fini.1,0);
///    //extra sugar
///    //re-use the returned value from your branches functions
///    match fini.1 {
///        1 => {
///            println!("moved through ok action")
///        }
///        0 => {
///            println!("moved through error action")
///        }
///        _ => {
///            //not possible due to our functions
///        }
///    }
///     /*
///     if let 1=fini.1{
///     }
///     
///     if let 0=fini.1{
///     }
///     */
///     
///     //super-extra sugar
///     //convert Result<i32,ParseIntError> to Option<i32>
///     let option=round_about!(fini.0 => Option);
///     assert_eq!(option,None);
///}
///fn ok_action() -> i32 {
///    println!("Ok Action branch");
///    1
///}
///fn error_action() -> i32 {
///    println!("Error Action branch");
///    0
///}
/// ```
#[macro_export]
macro_rules! dbg_result {
    ($e:expr) => {{

        println!("\n---------------------------------------------------------------------");
        println!("----------------------------Debug started----------------------------\n");
        match &$e {
            Ok(success) => {
                println!(
                    "[{}:{}:{}]\nsuccessful op linked to `{}` produced value = {:#?}",
                    file!(),
                    line!(),
                    column!(),
                    stringify!($e),
                    &success as &dyn std::fmt::Debug
                )
            }
            Err(failure) => {
                eprintln!(
                    "[{}:{}:{}]\n{} = failed with error: {:#?}",
                    file!(),
                    line!(),
                    column!(),
                    stringify!($e),
                    &&failure as &dyn std::fmt::Debug
                )
            }
        }
        println!("\n----------------------------Debug finished----------------------------");
        println!("----------------------------------------------------------------------\n");
        $e
    }};
    ($e:expr;Private) => {{
        match &$e {
            Ok(success) => {
                println!(
                    "[{}:{}:{}]\nsuccessful op linked to `{}` produced value = {:#?}",
                    file!(),
                    line!(),
                    column!(),
                    stringify!($e),
                    &success as &dyn std::fmt::Debug
                )
            }
            Err(failure) => {
                eprintln!(
                    "[{}:{}:{}]\n{} = failed with error: {:#?}",
                    file!(),
                    line!(),
                    column!(),
                    stringify!($e),
                    &&failure as &dyn std::fmt::Debug
                )
            }
        }
        $e
    }};

    ($e:expr,$ok_action:ident,$error_action:ident) => {{
        println!("\n---------------------------------------------------------------------");
        println!("----------------------------Debug started----------------------------\n");
        let _ = dbg_result!(&$e;Private);
        let tmp;
        match &$e {
            Ok(success) => tmp = $ok_action(),
            Err(_) => tmp = $error_action(),
        }
        println!("\n----------------------------Debug finished----------------------------");
        println!("----------------------------------------------------------------------\n");
        ($e, tmp)
    }};

    ($x:ident)=>{
        compile_error!("this macro accepts only result types");
    }
}

#[cfg(not(feature = "unit_error"))]
/// # turn result to option and vice versa
///`round_about!` the easiest way to
/// ## round `Result<T,E>` to `Option<T>`
/// - if your perspective is : Ok(always matters), Err(sometimes don't)
/// then `round_about!` is your mate.
/// - sometimes you just want an `Option<T>` instead of `Result`
///
/// ```rust
/// use round_about::round_about;
/// use std::num::ParseIntError;
/// let result:Result<i32, ParseIntError>="32".parse::<i32>();
/// let option:Option<i32>=round_about!(result => Option);
/// if let Some(value)=option{
///     assert_eq!(value,32);
/// }
/// ```
///
/// ## round `Option<T>` to `Result<T,()>`
/// - sometimes you just want to return `Result<T,()>` instead of `Option<T>`.
/// - notice that unit type `()` does not implement Error trait, so it can't be type erased using `Box<dyn Error>`
/// which is very useful with propogational `?`"
/// - to use type erase error read next section.
/// ```rust
/// use round_about::{round_about,dbg_result};
/// let option:Option<i32>=Some(12);
/// let result:Result<i32, ()>=round_about!(option => Result);
/// if let Ok(value)=result{
///     assert_eq!(value,12);
/// }
/// ```
///
/// ## round `Option<T>` to `Result<T,UnitError>`
/// - `round_about::UnitError` is available thru feature `unit_error`
/// - `round_about::UnitError` implements `std::error::Error` so it can be type-erased
/// using `Box<dyn Error>`
/// - to opt-in add this to your `Cargo.toml`
/// ```toml
/// [dependencies.round_about]
/// version="0.1.0"
/// features=["unit_error"]
/// ```
/// - the next segment of code will compile only with feature `unit_error`
/// ```compile_fail
/// use round_about::*;
/// use std::error::Error;
/// fn main()->Result<(),Box<dyn Error>>{
/// let i=probogate_error_from_option()?;
/// Ok(())
/// }
/// fn probogate_error_from_option()->Result<i32,Box<dyn Error>>{
/// let v=vec![1,2,3];
/// let i=v.get(5);
/// let r=round_about!(i => Result)?;
/// Ok(1)
/// }
/// ```
#[macro_export]
macro_rules! round_about {
    ($result:expr => Option) => {
        match $result {
            Ok(success) => Some(success),
            Err(failure) => None,
        }
    };

    ($option:expr => Result) => {
        match $option {
            Some(success) => Ok(success),
            None => Err(()),
        }
    };
}
#[doc = "include"]
#[cfg(feature = "unit_error")]
#[macro_export]
macro_rules! round_about {
    ($result:expr => Option) => {
        match $result {
            Ok(success) => Some(success),
            Err(failure) => None,
        }
    };

    ($option:expr => Result) => {
        match $option {
            Some(success) => Ok(success),
            None => Err(UnitError),
        }
    };
}

#[cfg(feature = "unit_error")]
use std::fmt::Debug;

#[cfg(feature = "unit_error")]
use std::{error::Error, fmt::Display};

#[cfg(feature = "unit_error")]

pub struct UnitError;
#[cfg(feature = "unit_error")]
impl UnitError {
    fn getmeta(&self) -> String {
        let fi = file!();
        fi.into()
    }
}
#[cfg(feature = "unit_error")]
impl Display for UnitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "opaque unit error")
    }
}
#[cfg(feature = "unit_error")]
impl Debug for UnitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "opaque unit error, error occured")
    }
}
#[cfg(feature = "unit_error")]
impl Error for UnitError {}
