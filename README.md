# round_about

Fast debugging for `Result` types and easy conversions between `Result` and `Option`.
> ## for detailed usage see documentation and [examples](/examples/)

# examples
[debug.rs](/examples/debug.rs)

[debug with actions](/examples/debug_actions.rs)

[result to option](/examples/r_to_o.rs)
```rust
use round_about::{dbg_result, round_about};

// Debug your Result
let process = "37".parse::<i32>();
dbg_result!(&process);

// Convert Result → Option
let result: Result<i32, _> = "32".parse();
let option: Option<i32> = round_about!(result => Option);

// Convert Option → Result
let option: Option<i32> = Some(12);
let result: Result<i32, ()> = round_about!(option => Result);
```

# Installation
```toml
[dependencies]
round_about = "0.1.0"
```

With `UnitError` (implements `std::error::Error`):
```toml
round_about = { version = "0.1.0", features = ["unit_error"] }
```

# License
`MIT OR Apache-2.0`

