//! Key names as WebDriver input actions spell them: named keys are code
//! points of the private use area, characters are themselves.

/// `KeyboardEvent.key` names and their WebDriver code points.
const NAMED: [(&str, char); 27] = [
    ("Cancel", '\u{E001}'),
    ("Help", '\u{E002}'),
    ("Backspace", '\u{E003}'),
    ("Tab", '\u{E004}'),
    ("Clear", '\u{E005}'),
    ("Enter", '\u{E007}'),
    ("Shift", '\u{E008}'),
    ("Control", '\u{E009}'),
    ("Alt", '\u{E00A}'),
    ("Pause", '\u{E00B}'),
    ("Escape", '\u{E00C}'),
    ("PageUp", '\u{E00E}'),
    ("PageDown", '\u{E00F}'),
    ("End", '\u{E010}'),
    ("Home", '\u{E011}'),
    ("ArrowLeft", '\u{E012}'),
    ("ArrowUp", '\u{E013}'),
    ("ArrowRight", '\u{E014}'),
    ("ArrowDown", '\u{E015}'),
    ("Insert", '\u{E016}'),
    ("Delete", '\u{E017}'),
    ("Meta", '\u{E03D}'),
    ("Esc", '\u{E00C}'),
    ("Return", '\u{E007}'),
    ("Del", '\u{E017}'),
    ("Space", ' '),
    ("Spacebar", ' '),
];
/// The code point of F1; F2 to F12 follow it.
const F1: u32 = 0xE031;

/// The WebDriver value of a key name, or `None` when it names no key.
pub fn key_value(name: &str) -> Option<String> {
    if let Some((_, value)) = NAMED.iter().find(|(known, _)| *known == name) {
        return Some(value.to_string());
    }
    if let Some(n) = name.strip_prefix('F').and_then(|n| n.parse::<u32>().ok())
        && (1..=12).contains(&n)
    {
        return char::from_u32(F1 + n - 1).map(String::from);
    }
    let mut chars = name.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if !is_private_use(c) => Some(c.to_string()),
        _ => None,
    }
}

/// Key actions that type `text`, one key per character; a line break is
/// Enter.
pub fn typing(text: &str) -> Vec<serde_json::Value> {
    text.chars()
        .filter(|c| !is_private_use(*c) && (*c == '\n' || !c.is_control()))
        .flat_map(|c| {
            let value = if c == '\n' {
                '\u{E007}'.to_string()
            } else {
                c.to_string()
            };
            press_and_release(&value)
        })
        .collect()
}

/// The down and up actions of one key.
pub fn press_and_release(value: &str) -> [serde_json::Value; 2] {
    [
        serde_json::json!({ "type": "keyDown", "value": value }),
        serde_json::json!({ "type": "keyUp", "value": value }),
    ]
}

/// WebDriver reads private use code points as named keys.
fn is_private_use(c: char) -> bool {
    ('\u{E000}'..='\u{F8FF}').contains(&c)
}

#[cfg(test)]
mod tests {
    use super::key_value;

    #[test]
    fn names_map_to_webdriver_keys_and_characters_to_themselves() {
        assert_eq!(key_value("Enter").as_deref(), Some("\u{E007}"));
        assert_eq!(key_value("F12").as_deref(), Some("\u{E03C}"));
        assert_eq!(key_value("я").as_deref(), Some("я"));
        assert_eq!(key_value("Enterr"), None);
        assert_eq!(key_value("F13"), None);
    }
}
