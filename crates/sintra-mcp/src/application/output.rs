//! Turns a tool result into text for the model.

use rmcp::model::{CallToolResult, ContentBlock, ResourceContents};

/// The result's text: text blocks as they are, embedded text resources by
/// content, other media as a short note, and the structured result when
/// there is no text. Cut to `max_chars` with a note saying how much was left
/// out.
pub fn render(result: &CallToolResult, max_chars: usize) -> String {
    let mut parts: Vec<String> = result.content.iter().map(block).collect();
    if parts.iter().all(|p| p.trim().is_empty())
        && let Some(structured) = &result.structured_content
    {
        parts = vec![structured.to_string()];
    }
    let mut text = parts.join("\n");
    if result.is_error == Some(true) {
        text = format!("the tool reported an error: {text}");
    }
    truncate(&text, max_chars)
}

fn block(block: &ContentBlock) -> String {
    match block {
        ContentBlock::Text(text) => text.text.clone(),
        ContentBlock::Image(image) => format!("[image {} omitted]", image.mime_type),
        ContentBlock::Audio(audio) => format!("[audio {} omitted]", audio.mime_type),
        ContentBlock::Resource(embedded) => match &embedded.resource {
            ResourceContents::TextResourceContents { uri, text, .. } => format!("{uri}:\n{text}"),
            ResourceContents::BlobResourceContents { uri, .. } => {
                format!("[binary resource {uri} omitted]")
            }
            _ => "[resource omitted]".to_owned(),
        },
        ContentBlock::ResourceLink(link) => format!("[resource link {}]", link.uri),
        _ => "[content omitted]".to_owned(),
    }
}

fn truncate(text: &str, max_chars: usize) -> String {
    let total = text.chars().count();
    match text.char_indices().nth(max_chars) {
        Some((cut, _)) => format!(
            "{}\n[output truncated: {max_chars} of {total} characters shown]",
            &text[..cut]
        ),
        None => text.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::render;
    use rmcp::model::{CallToolResult, ContentBlock};

    #[test]
    fn long_output_is_cut_with_a_note() {
        let result = CallToolResult::success(vec![ContentBlock::text("x".repeat(50))]);
        let text = render(&result, 10);
        assert!(text.starts_with("xxxxxxxxxx\n"), "{text}");
        assert!(text.ends_with("[output truncated: 10 of 50 characters shown]"));
    }
}
