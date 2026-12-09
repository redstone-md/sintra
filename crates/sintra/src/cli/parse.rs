//! `sintra parse`: a debugging aid for the addressing and fast-path grammars.

use sintra_voice::{Addressing, FastPath};

pub fn run(phrase: &str) -> anyhow::Result<()> {
    let addressed = Addressing::default().resolve(phrase);
    let intent = FastPath::default().parse(&addressed.text);
    let report = serde_json::json!({
        "addressed": addressed.by_name,
        "text": addressed.text,
        "fast_intent": intent,
    });
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
