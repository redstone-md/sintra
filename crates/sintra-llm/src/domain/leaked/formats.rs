//! Readers for each tool-call markup, turning a block into calls.

use serde_json::{Map, Value};

/// A call read from markup: the tool name as the model wrote it and its
/// arguments as a JSON object.
#[derive(Debug, Clone, PartialEq)]
pub struct LeakedCall {
    /// Tool name in wire spelling, such as `time__now`.
    pub name: String,
    /// Arguments object.
    pub arguments: Value,
}

/// Reads one markup family. `None` means the block is not a usable call.
pub(crate) trait CallReader {
    /// The calls in `body`, a normalized block with its tags.
    fn read(&self, body: &str) -> Option<Vec<LeakedCall>>;
}

/// DeepSeek V3.2 DSML: `invoke` tags holding `parameter` tags whose
/// `string="true"` value is raw text and `string="false"` value is JSON.
pub(crate) struct DsmlReader;

impl DsmlReader {
    const INVOKE: &'static str = "<|DSML|invoke";
    const INVOKE_END: &'static str = "</|DSML|invoke>";
    const PARAMETER: &'static str = "<|DSML|parameter";
    const PARAMETER_END: &'static str = "</|DSML|parameter>";

    fn invoke(segment: &str) -> Option<LeakedCall> {
        let (head, mut rest) = segment.split_once('>')?;
        let name = attribute(head, "name")?.trim();
        let mut arguments = Map::new();
        while let Some(at) = rest.find(Self::PARAMETER) {
            let (tag, after) = rest[at + Self::PARAMETER.len()..].split_once('>')?;
            let (raw, after) = after.split_once(Self::PARAMETER_END)?;
            let key = attribute(tag, "name")?;
            arguments.insert(key.to_owned(), Self::value(raw, attribute(tag, "string")));
            rest = after;
        }
        (!name.is_empty()).then(|| LeakedCall {
            name: name.to_owned(),
            arguments: Value::Object(arguments),
        })
    }

    /// Strings are written as is; other values as JSON, which a model
    /// sometimes gets wrong, and then the text is the best guess.
    fn value(raw: &str, string: Option<&str>) -> Value {
        if string == Some("true") {
            return Value::String(raw.to_owned());
        }
        serde_json::from_str(raw.trim()).unwrap_or_else(|_| Value::String(raw.to_owned()))
    }
}

impl CallReader for DsmlReader {
    fn read(&self, body: &str) -> Option<Vec<LeakedCall>> {
        body.split(Self::INVOKE)
            .skip(1)
            .map(|segment| {
                let segment = segment.split(Self::INVOKE_END).next().unwrap_or(segment);
                Self::invoke(segment)
            })
            .collect()
    }
}

/// Special-token calls: DeepSeek V3 `function<|tool_sep|>name` followed by a
/// fenced JSON block, V3.1 `name<|tool_sep|>{json}`, and Kimi K2
/// `functions.name:0<|tool_call_argument_begin|>{json}`.
pub(crate) struct SpecialTokenReader;

impl SpecialTokenReader {
    const CALL: &'static str = "<|tool_call_begin|>";
    const CALL_END: &'static str = "<|tool_call_end|>";
    const KIMI_ARGUMENTS: &'static str = "<|tool_call_argument_begin|>";
    const SEPARATOR: &'static str = "<|tool_sep|>";

    fn call(entry: &str) -> Option<LeakedCall> {
        let (name, arguments) = match entry.split_once(Self::KIMI_ARGUMENTS) {
            Some(split) => split,
            None => {
                let (head, rest) = entry.split_once(Self::SEPARATOR)?;
                if head.trim() == "function" {
                    rest.split_once('\n').unwrap_or((rest, ""))
                } else {
                    (head, rest)
                }
            }
        };
        let name = name.trim();
        let name = name.strip_prefix("functions.").unwrap_or(name);
        let name = match name.rsplit_once(':') {
            Some((base, index)) if index.chars().all(|c| c.is_ascii_digit()) => base,
            _ => name,
        };
        let arguments = arguments.split("<|").next().unwrap_or_default();
        if name.is_empty() {
            return None;
        }
        Some(LeakedCall {
            name: name.to_owned(),
            arguments: object(unfence(arguments))?,
        })
    }
}

impl CallReader for SpecialTokenReader {
    fn read(&self, body: &str) -> Option<Vec<LeakedCall>> {
        body.split(Self::CALL)
            .skip(1)
            .map(|entry| Self::call(entry.split(Self::CALL_END).next().unwrap_or(entry)))
            .collect()
    }
}

/// Hermes and Qwen: a JSON object with `name` and `arguments` (or
/// `parameters`), the arguments sometimes encoded as a JSON string.
pub(crate) struct HermesReader;

impl CallReader for HermesReader {
    fn read(&self, body: &str) -> Option<Vec<LeakedCall>> {
        let inner = body.strip_prefix("<tool_call>")?;
        let inner = inner.strip_suffix("</tool_call>").unwrap_or(inner);
        let call: Value = serde_json::from_str(unfence(inner)).ok()?;
        let name = call.get("name")?.as_str()?.trim();
        let arguments = match call.get("arguments").or_else(|| call.get("parameters")) {
            None | Some(Value::Null) => Value::Object(Map::new()),
            Some(Value::String(text)) => object(text)?,
            Some(value) if value.is_object() => value.clone(),
            Some(_) => return None,
        };
        (!name.is_empty()).then(|| {
            vec![LeakedCall {
                name: name.to_owned(),
                arguments,
            }]
        })
    }
}

/// The value of `key="…"` inside a tag.
fn attribute<'a>(tag: &'a str, key: &str) -> Option<&'a str> {
    let marker = format!("{key}=\"");
    let start = tag.find(&marker)? + marker.len();
    let len = tag[start..].find('"')?;
    Some(&tag[start..start + len])
}

/// `text` without a surrounding Markdown code fence.
fn unfence(text: &str) -> &str {
    let text = text.trim();
    let Some(inner) = text.strip_prefix("```") else {
        return text;
    };
    let inner = inner.strip_prefix("json").unwrap_or(inner);
    inner.strip_suffix("```").unwrap_or(inner).trim()
}

/// Arguments text as a JSON object; empty text is no arguments.
fn object(text: &str) -> Option<Value> {
    if text.trim().is_empty() {
        return Some(Value::Object(Map::new()));
    }
    serde_json::from_str::<Value>(text)
        .ok()
        .filter(Value::is_object)
}
