//! `acl.toml` parsing and sender resolution.

use crate::{AccessRequest, Acl, Assurance, Decision};
use sintra_shared::{ChannelId, Locale};

const EXAMPLE: &str = include_str!("../../../../configs/acl.example.toml");

fn telegram() -> ChannelId {
    ChannelId::new("telegram")
}

#[test]
fn the_shipped_example_resolves_people_and_ignores_strangers() {
    let acl = Acl::from_toml(EXAMPLE).expect("example acl must stay valid");
    let alex = acl
        .directory
        .resolve(&telegram(), "123456789", Locale::En)
        .unwrap();
    assert_eq!(alex.id.as_str(), "alex");
    assert_eq!(alex.locale, Locale::Ru, "the person's locale wins");
    let decision = acl.policy.decide(&AccessRequest {
        principal: &alex,
        assurance: Assurance::Account,
        capability: "anything",
        audience: 3,
    });
    assert_eq!(decision, Decision::Allow);

    // getting-started.md relies on strangers being ignored and logged.
    assert!(
        acl.directory
            .resolve(&telegram(), "42", Locale::En)
            .is_none()
    );
    assert_eq!(
        acl.directory
            .accounts_with_role(&ChannelId::new("discord"), "owner"),
        ["987654321098765432"]
    );
    let same_id_elsewhere =
        acl.directory
            .resolve(&ChannelId::new("discord"), "123456789", Locale::En);
    assert!(same_id_elsewhere.is_none());

    let with_guests = EXAMPLE.replace("# [guests]", "[guests]").replacen(
        "# roles = [\"guest\"]",
        "roles = [\"guest\"]",
        1,
    );
    let acl = Acl::from_toml(&with_guests).expect("uncommented guests stay valid");
    let guest = acl
        .directory
        .resolve(&telegram(), "42", Locale::En)
        .unwrap();
    assert_eq!(guest.id.as_str(), "guest:telegram:42");
    assert!(guest.has_role("guest"));
}

#[test]
fn without_guests_unknown_senders_are_not_resolved() {
    let acl = Acl::from_toml("[[people]]\nid = \"a\"\naccounts = [\"telegram:1\"]\n").unwrap();
    assert!(
        acl.directory
            .resolve(&telegram(), "1", Locale::Ru)
            .is_some()
    );
    assert!(
        acl.directory
            .resolve(&telegram(), "2", Locale::Ru)
            .is_none()
    );
    assert!(
        Acl::owner_only()
            .directory
            .resolve(&telegram(), "1", Locale::Ru)
            .is_none()
    );
}

#[test]
fn malformed_people_are_rejected() {
    let person =
        |id: &str, accounts: &str| format!("[[people]]\nid = \"{id}\"\naccounts = [{accounts}]\n");
    for bad in [
        format!("{}{}", person("a", ""), person("a", "")),
        format!(
            "{}{}",
            person("a", "\"telegram:1\""),
            person("b", "\"telegram:1\"")
        ),
        person("a", "\"telegram\""),
        person("a", "\":1\""),
        person("a", "\"telegram:\""),
        person("", ""),
        person("guest:x", ""),
        "[[people]]\nid = \"a\"\nrole = [\"owner\"]\n".to_owned(),
        "[guests]\nroles = []\nextra = 1\n".to_owned(),
    ] {
        assert!(Acl::from_toml(&bad).is_err(), "{bad}");
    }
}

#[test]
fn a_missing_file_falls_back_to_the_owner_only_policy() {
    let dir = std::env::temp_dir().join("sintra-acl-missing-test");
    assert!(Acl::load(&dir.join("acl.toml")).unwrap().is_none());
    let owner = crate::Principal {
        id: sintra_shared::PrincipalId::new("cli"),
        roles: vec![crate::Role::new("owner")],
        locale: Locale::En,
    };
    let request = AccessRequest {
        principal: &owner,
        assurance: Assurance::Account,
        capability: "time.now",
        audience: 1,
    };
    assert_eq!(Acl::owner_only().policy.decide(&request), Decision::Allow);
}
