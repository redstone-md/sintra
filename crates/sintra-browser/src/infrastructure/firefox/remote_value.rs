//! Turns a BiDi `script.RemoteValue` into plain JSON, as a value returned
//! by value over the DevTools protocol looks.

use serde_json::{Map, Value};

/// `remote` as JSON. Values JSON cannot hold (functions, nodes, windows)
/// become their type in brackets, such as `"[function]"`.
pub fn to_json(remote: &Value) -> Value {
    let kind = remote.get("type").and_then(Value::as_str).unwrap_or("");
    let inner = remote.get("value");
    match kind {
        "undefined" | "null" => Value::Null,
        // Numbers JSON cannot hold (NaN, Infinity, -0) come as strings.
        "string" | "boolean" | "number" | "bigint" | "date" => {
            inner.cloned().unwrap_or(Value::Null)
        }
        "array" | "set" | "nodelist" | "htmlcollection" => Value::Array(
            inner
                .and_then(Value::as_array)
                .map(|items| items.iter().map(to_json).collect())
                .unwrap_or_default(),
        ),
        "object" | "map" => Value::Object(entries(inner)),
        "regexp" => {
            let pattern = inner.and_then(|v| v.get("pattern")).and_then(Value::as_str);
            let flags = inner.and_then(|v| v.get("flags")).and_then(Value::as_str);
            Value::String(format!(
                "/{}/{}",
                pattern.unwrap_or(""),
                flags.unwrap_or("")
            ))
        }
        other => Value::String(format!("[{other}]")),
    }
}

/// An object's `[key, value]` pairs; keys are strings or remote values.
fn entries(inner: Option<&Value>) -> Map<String, Value> {
    let pairs = inner.and_then(Value::as_array).cloned().unwrap_or_default();
    pairs
        .iter()
        .filter_map(|pair| {
            let key = pair.get(0)?;
            let key = match key {
                Value::String(name) => name.clone(),
                remote => match to_json(remote) {
                    Value::String(name) => name,
                    other => other.to_string(),
                },
            };
            Some((key, to_json(pair.get(1)?)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::to_json;
    use serde_json::json;

    #[test]
    fn nested_values_read_as_plain_json() {
        let remote = json!({"type": "object", "value": [
            ["n", {"type": "number", "value": 2}],
            ["list", {"type": "array", "value": [
                {"type": "string", "value": "a"},
                {"type": "undefined"},
                {"type": "function"}
            ]}]
        ]});
        assert_eq!(
            to_json(&remote),
            json!({"n": 2, "list": ["a", null, "[function]"]})
        );
    }
}
