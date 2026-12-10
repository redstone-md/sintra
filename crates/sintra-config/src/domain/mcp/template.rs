//! `${NAME}` references to secrets inside header and environment values.

use crate::domain::secret::SecretName;

/// The secret names `value` references, in order. A `$` not followed by
/// `{NAME}` is kept as text; an unclosed `${` or a name that may not be used
/// is an error.
pub fn secret_refs(value: &str) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    walk(value, |part| {
        if let Part::Ref(name) = part {
            names.push(name.to_owned());
        }
    })?;
    Ok(names)
}

/// `value` with every `${NAME}` replaced by `lookup(NAME)`. Fails naming the
/// first secret that is not set, never its value.
pub fn expand(value: &str, lookup: impl Fn(&str) -> Option<String>) -> Result<String, String> {
    let mut out = String::with_capacity(value.len());
    let mut missing = None;
    walk(value, |part| match part {
        Part::Text(text) => out.push_str(text),
        Part::Ref(name) => match lookup(name) {
            Some(secret) => out.push_str(&secret),
            None => {
                missing.get_or_insert_with(|| name.to_owned());
            }
        },
    })?;
    match missing {
        Some(name) => Err(format!("secret {name} is not set")),
        None => Ok(out),
    }
}

enum Part<'a> {
    Text(&'a str),
    Ref(&'a str),
}

fn walk<'a>(value: &'a str, mut visit: impl FnMut(Part<'a>)) -> Result<(), String> {
    let mut rest = value;
    while let Some(start) = rest.find("${") {
        visit(Part::Text(&rest[..start]));
        let after = &rest[start + 2..];
        let end = after
            .find('}')
            .ok_or_else(|| "unclosed ${ in a value".to_owned())?;
        let name = &after[..end];
        if !SecretName::is_provider_key(name) {
            return Err(format!(
                "${{{name}}} must name a secret such as ${{API_TOKEN}}, \
                 not a SINTRA_ variable or a bot token"
            ));
        }
        visit(Part::Ref(name));
        rest = &after[end + 1..];
    }
    visit(Part::Text(rest));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{expand, secret_refs};

    #[test]
    fn references_expand_and_bad_ones_are_refused() {
        assert_eq!(
            secret_refs("Bearer ${DOCS_TOKEN}").unwrap(),
            vec!["DOCS_TOKEN"]
        );
        let lookup = |name: &str| (name == "DOCS_TOKEN").then(|| "t0k".to_owned());
        assert_eq!(
            expand("Bearer ${DOCS_TOKEN}", lookup).unwrap(),
            "Bearer t0k"
        );
        assert_eq!(expand("cost $5", lookup).unwrap(), "cost $5");
        assert!(
            expand("${OTHER_TOKEN}", lookup)
                .unwrap_err()
                .contains("OTHER_TOKEN")
        );
        assert!(secret_refs("${SINTRA_GATEWAY_TOKEN}").is_err());
        assert!(secret_refs("${TELEGRAM_BOT_TOKEN}").is_err());
        assert!(secret_refs("${OPEN").is_err());
    }
}
