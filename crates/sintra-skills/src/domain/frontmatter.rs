//! Reads `SKILL.md`: YAML (or JSON) frontmatter between `---` lines, then
//! Markdown.

use crate::domain::error::SkillError;
use crate::domain::skill::{MAX_DESCRIPTION, valid_name};
use serde::Deserialize;

/// The parts of `SKILL.md` Sintra uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillDocument {
    /// `name`, or the directory name when the frontmatter has none.
    pub name: String,
    /// `description`, or the first paragraph line of the body.
    pub description: String,
    /// The Markdown after the frontmatter.
    pub body: String,
    /// `enabled`, `true` when missing.
    pub enabled: bool,
}

#[derive(Deserialize)]
struct Front {
    name: Option<String>,
    description: Option<String>,
    enabled: Option<bool>,
}

/// Parses `text`; `fallback_name` is the skill's directory name. Other
/// frontmatter keys (license, allowed-tools, metadata) are ignored;
/// `enabled: false` is Sintra's own key for a switched-off skill.
pub fn parse(text: &str, fallback_name: &str) -> Result<SkillDocument, SkillError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let (front, body) = split(text);
    let front: Front = match front {
        Some(yaml) => yaml_serde::from_str(yaml)
            .map_err(|e| SkillError::Invalid(format!("frontmatter: {e}")))?,
        None => Front {
            name: None,
            description: None,
            enabled: None,
        },
    };
    let name = front
        .name
        .map(|n| n.trim().to_owned())
        .unwrap_or_else(|| fallback_name.to_owned());
    if !valid_name(&name) {
        return Err(SkillError::InvalidName(name));
    }
    let description = front
        .description
        .map(|d| d.trim().to_owned())
        .filter(|d| !d.is_empty())
        .or_else(|| first_paragraph(body))
        .ok_or_else(|| SkillError::Invalid("description is missing".into()))?;
    if description.chars().count() > MAX_DESCRIPTION {
        return Err(SkillError::Invalid(format!(
            "description is longer than {MAX_DESCRIPTION} characters"
        )));
    }
    Ok(SkillDocument {
        name,
        description,
        body: body.trim().to_owned(),
        enabled: front.enabled.unwrap_or(true),
    })
}

/// The frontmatter keys as written, so an edit keeps the ones Sintra does
/// not use (license, allowed-tools, metadata). Empty when there is none or
/// it is not a mapping.
pub fn front_fields(text: &str) -> yaml_serde::Mapping {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    split(text)
        .0
        .and_then(|yaml| yaml_serde::from_str(yaml).ok())
        .unwrap_or_default()
}

fn split(text: &str) -> (Option<&str>, &str) {
    let Some(rest) = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))
    else {
        return (None, text);
    };
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            return (Some(&rest[..offset]), &rest[offset + line.len()..]);
        }
        offset += line.len();
    }
    (None, text)
}

fn first_paragraph(body: &str) -> Option<String> {
    body.lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn frontmatter_and_fallbacks() {
        let doc = parse(
            "---\nname: weather\ndescription: \"Forecasts: use wttr.in\"\n\
             license: MIT\nmetadata: {emoji: x}\n---\n# Weather\nSteps.\n",
            "dir",
        )
        .unwrap();
        assert_eq!(doc.name, "weather");
        assert_eq!(doc.description, "Forecasts: use wttr.in");
        assert_eq!(doc.body, "# Weather\nSteps.");

        let json = parse("---\n{\"description\": \"JSON works\"}\n---\nBody", "notes").unwrap();
        assert_eq!(
            (json.name.as_str(), json.description.as_str()),
            ("notes", "JSON works")
        );

        let bare = parse("# Title\n\nFirst line explains.\n", "bare").unwrap();
        assert_eq!(bare.description, "First line explains.");

        assert!(parse("---\nname: bad_name\ndescription: x\n---\n", "d").is_err());
        assert!(parse("---\nname: ok\n---\n# Only a heading\n", "d").is_err());
    }
}
