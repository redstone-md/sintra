//! The event stream of an observed turn.

use super::{OWNER_ALL, call, owner, setup, text};
use crate::{AgentEvent, StepStatus};
use sintra_llm::Usage;

#[tokio::test]
async fn an_observed_turn_reports_text_tools_usage_and_the_reply() {
    let usage = Usage {
        input_tokens: 10,
        output_tokens: 2,
    };
    let mut first = call("time.now");
    first.text = "Смотрю.".into();
    first.usage = Some(usage);
    let (agent, chain, _) = setup(OWNER_ALL, vec![first, text("Сейчас 14:05.")]);
    let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel();
    let reply = agent
        .run_observed(&chain, &owner(), &mut Vec::new(), "Который час?", &sender)
        .await
        .unwrap();

    let mut events = Vec::new();
    while let Ok(event) = receiver.try_recv() {
        events.push(event);
    }
    let delta = |text: &str| AgentEvent::TextDelta { text: text.into() };
    assert_eq!(
        events,
        [
            delta("Смотрю."),
            AgentEvent::Usage { usage },
            AgentEvent::ToolStart {
                name: "time.now".into()
            },
            AgentEvent::ToolEnd {
                name: "time.now".into(),
                status: StepStatus::Ok
            },
            delta("Сейчас 14:05."),
            AgentEvent::Done {
                reply: reply.clone()
            },
        ]
    );
    let json = serde_json::to_value(&events[2]).unwrap();
    assert_eq!(json["type"], "tool_start");
}
