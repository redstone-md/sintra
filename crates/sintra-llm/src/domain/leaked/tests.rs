//! Leaked markup from real providers, whole and streamed.

use super::Recovered;
use super::guard::MarkupGuard;
use serde_json::json;

/// DeepSeek V3.2 output as OpenRouter passed it on, typed parameters included.
const DSML: &str = "Сейчас включу.\n\n<｜DSML｜function_calls>\n\
<｜DSML｜invoke name=\"music__play\">\n\
<｜DSML｜parameter name=\"query\" string=\"true\">9 грамм</｜DSML｜parameter>\n\
<｜DSML｜parameter name=\"volume\" string=\"false\">40</｜DSML｜parameter>\n\
<｜DSML｜parameter name=\"tags\" string=\"false\">[\"rap\"]</｜DSML｜parameter>\n\
</｜DSML｜invoke>\n</｜DSML｜function_calls>";

#[test]
fn dsml_calls_are_read_with_typed_parameters() {
    let recovered = Recovered::from_text(DSML).unwrap();
    assert_eq!(recovered.text, "Сейчас включу.");
    assert!(!recovered.malformed);
    assert_eq!(recovered.calls.len(), 1);
    assert_eq!(recovered.calls[0].name, "music__play");
    assert_eq!(
        recovered.calls[0].arguments,
        json!({"query": "9 грамм", "volume": 40, "tags": ["rap"]})
    );
}

#[test]
fn dsml_with_doubled_bars_and_a_short_opener_is_read() {
    let text = "<｜｜DSML｜｜calls>\n<｜｜DSML｜｜invoke name=\"browser__navigate\">\n\
<｜｜DSML｜｜parameter name=\"tab\" string=\"true\">t9</｜｜DSML｜｜parameter>\n\
<｜｜DSML｜｜parameter name=\"url\" string=\"true\">https://lichess.org/</｜｜DSML｜｜parameter>\n\
</｜｜DSML｜｜invoke>\n</｜｜DSML｜｜calls>";
    let recovered = Recovered::from_text(text).unwrap();
    assert_eq!(recovered.text, "");
    assert!(!recovered.malformed);
    assert_eq!(recovered.calls[0].name, "browser__navigate");
    assert_eq!(
        recovered.calls[0].arguments,
        json!({"tab": "t9", "url": "https://lichess.org/"})
    );
}

#[test]
fn hermes_and_special_token_calls_are_read() {
    let hermes = "<tool_call>\n{\"name\": \"time__now\", \"arguments\": \"{\\\"tz\\\": \\\"UTC\\\"}\"}\n</tool_call>";
    let recovered = Recovered::from_text(hermes).unwrap();
    assert_eq!(recovered.text, "");
    assert_eq!(recovered.calls[0].name, "time__now");
    assert_eq!(recovered.calls[0].arguments, json!({"tz": "UTC"}));

    let deepseek = "<｜tool▁calls▁begin｜><｜tool▁call▁begin｜>function<｜tool▁sep｜>time__now\n\
                    ```json\n{\"tz\": \"UTC\"}\n```<｜tool▁call▁end｜><｜tool▁calls▁end｜>";
    let kimi = "<|tool_calls_section_begin|><|tool_call_begin|>functions.time__now:0\
                <|tool_call_argument_begin|>{\"tz\": \"UTC\"}<|tool_call_end|><|tool_calls_section_end|>";
    for text in [deepseek, kimi] {
        let recovered = Recovered::from_text(text).unwrap();
        assert_eq!(recovered.calls.len(), 1, "{text}");
        assert_eq!(recovered.calls[0].name, "time__now");
        assert_eq!(recovered.calls[0].arguments, json!({"tz": "UTC"}));
    }
}

#[test]
fn plain_text_is_left_alone() {
    for text in ["Привет! 2 < 3, а <b>жирный</b> — это HTML.", "a <| b", ""] {
        assert_eq!(Recovered::from_text(text), None);
    }
}

#[test]
fn unreadable_markup_is_removed_and_flagged() {
    let text = "Минуту.\n<｜DSML｜function_calls>\n<｜DSML｜invoke>сломано";
    let recovered = Recovered::from_text(text).unwrap();
    assert_eq!(recovered.text, "Минуту.");
    assert!(recovered.calls.is_empty());
    assert!(recovered.malformed);
}

/// Every split point, so no delta boundary lets a fragment of a tag through.
#[test]
fn streamed_markup_never_reaches_the_listener_at_any_split() {
    let text = format!("{DSML}\nГотово, 2 < 3.");
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    for &(cut, _) in &chars {
        for size in [1, 2, 7] {
            let mut guard = MarkupGuard::default();
            let mut shown = String::new();
            let mut deltas: Vec<&str> = vec![&text[..cut]];
            let rest = &text[cut..];
            let starts: Vec<usize> = rest.char_indices().map(|(i, _)| i).step_by(size).collect();
            for (n, &start) in starts.iter().enumerate() {
                let end = starts.get(n + 1).copied().unwrap_or(rest.len());
                deltas.push(&rest[start..end]);
            }
            for delta in deltas {
                let out = guard.push(delta);
                assert!(!out.contains('｜') && !out.contains("DSML"), "{out:?}");
                shown.push_str(&out);
            }
            shown.push_str(&guard.finish());
            assert_eq!(shown, "Сейчас включу.\n\n\nГотово, 2 < 3.");
        }
    }
}
