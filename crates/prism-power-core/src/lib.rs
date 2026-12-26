//! The calculations behind Prism Power. The window and the tests both enter through [`call`], so what is tested is what
//! ships.

pub mod distributions;
pub mod effects;
pub mod error;
mod means;
mod correlation;
mod linear;
mod proportions;
pub mod noncentral_t;
pub mod rcode;
pub mod request;
pub mod solve;
pub mod table;

use serde_json::{json, Value};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Runs one command. The error is `{ "errors": [{ "field", "message" }] }`, with an empty field for a problem that
/// belongs to no single input.
pub fn call(cmd: &str, args: Value) -> Result<Value, Value> {
    let failed = |errors: Vec<error::FieldError>| json!({ "errors": errors });
    let unread = |e: serde_json::Error| failed(vec![error::FieldError::new("", format!("The inputs couldn't be read: {e}"))]);
    match cmd {
        "version" => Ok(json!(VERSION)),
        "analyze" => solve::analyze(&serde_json::from_value(args).map_err(unread)?, true).map(|r| json!(r)).map_err(failed),
        "table" => table::table(&serde_json::from_value(args).map_err(unread)?).map(|t| json!(t)).map_err(failed),
        "effect" => effects::run(&serde_json::from_value(args).map_err(unread)?).map_err(failed),
        "r_code" => rcode::code(&serde_json::from_value(args).map_err(unread)?).map(|c| json!(c)).map_err(failed),
        "batch" => {
            let plans: Vec<request::Request> = serde_json::from_value(args).map_err(unread)?;
            Ok(table::batch(&plans).into_iter().map(|a| a.map_or_else(failed, |a| json!({ "ok": a }))).collect())
        }
        other => Err(failed(vec![error::FieldError::new("", format!("There is no command {other}."))])),
    }
}

/// The number of tails, asked for except in precision, which has no test.
fn tails_for(r: &request::Request, read: &mut request::Reader) -> u8 {
    if r.mode == request::Mode::Precision { 2 } else { read.tails(r) }
}
