//! Refuses secrets before they are stored: memory is copied into prompts
//! sent to the LLM provider, so passwords, keys and payment data never
//! belong there. A simple filter: it catches the usual wording and shapes,
//! not every possible secret.

use sintra_shared::DomainError;

/// Words that mark a credential or payment detail, matched in lowercase.
const MARKERS: &[&str] = &[
    "password",
    "passwd",
    "passcode",
    "пароль",
    "пароля",
    "паролем",
    "pin code",
    "pin-code",
    "пин-код",
    "пин код",
    "пинкод",
    "cvv",
    "cvc",
    "api key",
    "api_key",
    "apikey",
    "access token",
    "токен",
    "secret key",
    "private key",
    "приватный ключ",
    "seed phrase",
    "сид-фраз",
    "мнемоническ",
    "card number",
    "номер карты",
    "номер моей карты",
    "iban",
    "код из смс",
    "sms code",
    "one-time code",
];

/// Shortest run of digits checked as a payment card number.
const CARD_MIN_DIGITS: usize = 13;
/// Longest one.
const CARD_MAX_DIGITS: usize = 19;
/// Shortest word that looks like a generated key or token.
const TOKEN_MIN_CHARS: usize = 24;

/// Refuses text that looks like a password, key, token or card number.
pub fn refuse_sensitive(text: &str) -> Result<(), DomainError> {
    let lower = text.to_lowercase();
    let reason = if MARKERS.iter().any(|marker| lower.contains(marker)) {
        Some("it looks like a password, key or payment detail")
    } else if has_card_number(text) {
        Some("it contains what looks like a card number")
    } else if text.split_whitespace().any(looks_like_token) {
        Some("it contains what looks like a key or token")
    } else {
        None
    };
    match reason {
        Some(reason) => Err(DomainError::invalid(format!(
            "not stored: {reason}. Secrets are never kept in memory"
        ))),
        None => Ok(()),
    }
}

/// A run of 13 to 19 digits, spaces and dashes allowed, that passes the
/// Luhn check.
fn has_card_number(text: &str) -> bool {
    let mut digits = Vec::new();
    for c in text.chars().chain(std::iter::once('x')) {
        match c {
            '0'..='9' => digits.push(c as u8 - b'0'),
            ' ' | '-' if !digits.is_empty() => {}
            _ => {
                if (CARD_MIN_DIGITS..=CARD_MAX_DIGITS).contains(&digits.len()) && luhn(&digits) {
                    return true;
                }
                digits.clear();
            }
        }
    }
    false
}

fn luhn(digits: &[u8]) -> bool {
    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(i, &d)| {
            let d = u32::from(d);
            match i % 2 {
                0 => d,
                _ if d * 2 > 9 => d * 2 - 9,
                _ => d * 2,
            }
        })
        .sum();
    sum.is_multiple_of(10)
}

/// A long word mixing letters and digits, as generated keys do.
fn looks_like_token(word: &str) -> bool {
    word.chars().count() >= TOKEN_MIN_CHARS
        && word.chars().any(|c| c.is_ascii_digit())
        && word.chars().any(|c| c.is_ascii_alphabetic())
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/' | '+' | '='))
}
