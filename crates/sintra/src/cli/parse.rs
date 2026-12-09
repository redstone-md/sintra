//! `sintra parse`: a debugging aid for the addressing and fast-path grammars.

use sintra_voice::PhraseInterpreter;

pub fn run(phrase: &str) -> anyhow::Result<()> {
    let interpretation = PhraseInterpreter::default().interpret(phrase);
    println!("{}", serde_json::to_string_pretty(&interpretation)?);
    Ok(())
}
