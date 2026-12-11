//! The names voice turns give their speakers, so the model can tell the
//! people of a room apart in a shared history.

use sintra_channels::RoomMember;
use sintra_identity::Directory;
use sintra_shared::ChannelId;
use std::collections::HashMap;

/// Longest name kept; a longer nickname is cut.
const MAX_NAME_CHARS: usize = 32;
/// Digits of the platform id that tell two people of one name apart.
const SHORT_ID_DIGITS: usize = 4;

/// Labels for the people of one voice turn: the name `acl.toml` gives a
/// person, else their display name, with the end of their platform id added
/// when two people present share a name. A person keeps their label however
/// their nickname changes, as long as `acl.toml` names them.
pub struct SpeakerLabels {
    labels: HashMap<String, String>,
}

impl SpeakerLabels {
    /// Labels everyone in `members` (the people present and the speakers of
    /// the turn) on `channel`.
    pub fn new<'a>(
        directory: &Directory,
        channel: &ChannelId,
        members: impl IntoIterator<Item = &'a RoomMember>,
    ) -> Self {
        let mut names: HashMap<String, String> = HashMap::new();
        for member in members {
            names.entry(member.sender.clone()).or_insert_with(|| {
                let configured = directory.name(channel, &member.sender);
                clean(
                    configured.as_deref().unwrap_or(&member.name),
                    &member.sender,
                )
            });
        }
        let mut owners: HashMap<String, usize> = HashMap::new();
        for name in names.values() {
            *owners.entry(name.to_lowercase()).or_default() += 1;
        }
        let labels = names
            .into_iter()
            .map(|(sender, name)| {
                let label = if owners[&name.to_lowercase()] > 1 {
                    format!("{name} #{}", short_id(&sender))
                } else {
                    name
                };
                (sender, label)
            })
            .collect();
        Self { labels }
    }

    /// The label of `sender`, or a short id for someone not passed in.
    pub fn of(&self, sender: &str) -> String {
        self.labels
            .get(sender)
            .cloned()
            .unwrap_or_else(|| format!("#{}", short_id(sender)))
    }
}

/// The name without brackets and control characters, which would break the
/// `[Name] text` lines or pose as other speakers, and cut to a sane length.
fn clean(name: &str, sender: &str) -> String {
    let kept: String = name
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .filter(|c| !matches!(c, '[' | ']'))
        .collect();
    let words: Vec<&str> = kept.split_whitespace().collect();
    let name: String = words.join(" ").chars().take(MAX_NAME_CHARS).collect();
    if name.trim().is_empty() {
        format!("#{}", short_id(sender))
    } else {
        name.trim().to_owned()
    }
}

fn short_id(sender: &str) -> &str {
    let start = sender
        .char_indices()
        .rev()
        .nth(SHORT_ID_DIGITS - 1)
        .map_or(0, |(i, _)| i);
    &sender[start..]
}

#[cfg(test)]
mod tests {
    use super::SpeakerLabels;
    use sintra_channels::RoomMember;
    use sintra_identity::Acl;
    use sintra_shared::ChannelId;

    fn member(sender: &str, name: &str) -> RoomMember {
        RoomMember {
            sender: sender.into(),
            name: name.into(),
        }
    }

    #[test]
    fn acl_names_win_and_equal_names_get_a_short_id() {
        let acl = Acl::from_toml(
            "[[people]]\nid = \"alex\"\nname = \"Лёша\"\naccounts = [\"discord:1001\"]\n",
        )
        .unwrap();
        let present = [
            member("1001", "xX_alex_Xx"),
            member("2002", "Max"),
            member("3003", "max"),
            member("4004", "[Owner] hi\n"),
        ];
        let labels = SpeakerLabels::new(&acl.directory, &ChannelId::new("discord"), &present);
        assert_eq!(labels.of("1001"), "Лёша");
        assert_eq!(labels.of("2002"), "Max #2002");
        assert_eq!(labels.of("3003"), "max #3003");
        assert_eq!(labels.of("4004"), "Owner hi");
        assert_eq!(labels.of("98765"), "#8765");
    }
}
