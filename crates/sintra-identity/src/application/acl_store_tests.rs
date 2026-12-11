//! Saving `acl.toml` from the dashboard.

use crate::{
    AccessRequest, Acl, AclStore, Assurance, Decision, Directory, PersonEntry, PolicyError,
    ToolGate,
};
use sintra_shared::{ChannelId, Locale};

const FILE: &str = r#"# Family setup
[[people]]
id = "alex"
roles = ["owner"] # the one who runs Sintra
accounts = ["telegram:1"]

# Rules below
[[rules]]
roles = ["owner"]
allow = ["*"]
"#;

struct Fixture {
    _dir: tempfile::TempDir,
    store: AclStore,
    directory: Directory,
    gate: ToolGate,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("acl.toml");
    std::fs::write(&path, FILE).unwrap();
    let acl = Acl::from_toml(FILE).unwrap();
    let gate = ToolGate::new(acl.policy);
    // A clone stands for the copy the channel host holds.
    let directory = acl.directory.clone();
    let store = AclStore::new(path, acl.directory, gate.clone());
    Fixture {
        _dir: dir,
        store,
        directory,
        gate,
    }
}

fn sam() -> PersonEntry {
    PersonEntry {
        id: "sam".into(),
        name: Some("Sam".into()),
        roles: vec!["member".into()],
        locale: Some(Locale::En),
        timezone: None,
        accounts: vec!["telegram:2".into()],
    }
}

#[test]
fn a_saved_person_keeps_the_comments_and_applies_without_a_restart() {
    let f = fixture();
    let telegram = ChannelId::new("telegram");
    assert!(f.directory.resolve(&telegram, "2", Locale::Ru).is_none());

    f.store.save_person(None, sam()).unwrap();
    let mut alex = f.store.read().unwrap().people[0].clone();
    alex.name = Some("Alex".into());
    f.store.save_person(Some("alex"), alex).unwrap();

    let text = std::fs::read_to_string(f.store.path()).unwrap();
    for comment in [
        "# Family setup",
        "# the one who runs Sintra",
        "# Rules below",
    ] {
        assert!(text.contains(comment), "{comment} was lost:\n{text}");
    }
    assert!(text.contains("name = \"Alex\""));
    assert_eq!(
        std::fs::read_to_string(f.store.backup_path()).unwrap(),
        text.replace("name = \"Alex\"\n", ""),
        "the backup holds the file before the last save"
    );
    let sam = f.directory.resolve(&telegram, "2", Locale::Ru).unwrap();
    assert_eq!(sam.id.as_str(), "sam");
    assert_eq!(sam.locale, Locale::En);
}

#[test]
fn the_last_owner_cannot_be_removed_or_demoted() {
    let f = fixture();
    assert!(matches!(
        f.store.remove_person("alex"),
        Err(PolicyError::LastOwner)
    ));
    let mut alex = f.store.read().unwrap().people[0].clone();
    alex.roles = vec!["member".into()];
    assert!(matches!(
        f.store.save_person(Some("alex"), alex),
        Err(PolicyError::LastOwner)
    ));
    assert_eq!(std::fs::read_to_string(f.store.path()).unwrap(), FILE);
    assert!(!f.store.backup_path().exists());
}

#[test]
fn new_rules_reach_the_shared_gate() {
    let f = fixture();
    f.store.save_person(None, sam()).unwrap();
    let principal = f
        .directory
        .resolve(&ChannelId::new("telegram"), "2", Locale::En)
        .unwrap();
    let ask = || {
        f.gate.check(&AccessRequest {
            principal: &principal,
            assurance: Assurance::Account,
            capability: "time.now",
            audience: 1,
        })
    };
    assert_eq!(ask(), Decision::Deny);
    let mut rules = f.store.read().unwrap().rules;
    rules.push(crate::RuleEntry {
        roles: vec!["member".into()],
        allow: vec!["time.*".into()],
        min_assurance: Assurance::Room,
        confirm: crate::Confirm::None,
        max_audience: None,
    });
    f.store.set_rules(rules).unwrap();
    assert_eq!(ask(), Decision::Allow);
}
