//! Counts the words in its arguments. A structured module needs only JSON lines.

use std::error::Error;
use std::io::{self, Write};

use serde_json::{json, Value};

fn main() -> Result<(), Box<dyn Error>> {
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    let request: Value = serde_json::from_str(&line)?;
    if request["protocol_version"] != 1 {
        return Err("expected protocol version 1".into());
    }
    let id = &request["request_id"];
    let arguments = request["message"]["invoke"]["argv"]
        .as_array()
        .ok_or("expected an invoke message")?;

    send(id, json!({ "ready": {} }))?;
    let words: usize = arguments
        .iter()
        .filter_map(Value::as_str)
        .map(|text| text.split_whitespace().count())
        .sum();
    let report = if words == 0 {
        json!({ "status": "invalid", "message": "Give some text to count." })
    } else {
        json!({ "status": "ok", "payload": { "words": words } })
    };
    send(id, json!({ "terminal": report }))?;
    Ok(())
}

fn send(id: &Value, message: Value) -> io::Result<()> {
    let frame = json!({ "protocol_version": 1, "request_id": id, "message": message });
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{frame}")?;
    stdout.flush()
}
