//! The calculations behind Prism Power. The window and the tests both enter through [`call`], so what is tested is what
//! ships.

pub mod error;
pub mod noncentral_t;
pub mod t_independent;

use serde_json::{json, Value};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Runs one command. The error is `{ "errors": [{ "field", "message" }] }`, with an empty field for a problem that
/// belongs to no single input.
pub fn call(cmd: &str, args: Value) -> Result<Value, Value> {
    let failed = |errors: Vec<error::FieldError>| json!({ "errors": errors });
    match cmd {
        "version" => Ok(json!(VERSION)),
        "t_independent" => {
            let request = serde_json::from_value(args).map_err(|e| failed(vec![error::FieldError::new("", format!("The inputs couldn't be read: {e}"))]))?;
            t_independent::analyze(&request).map(|r| json!(r)).map_err(failed)
        }
        other => Err(failed(vec![error::FieldError::new("", format!("There is no command {other}."))])),
    }
}
