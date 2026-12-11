//! Editing workspace skills from the dashboard.

use crate::SkillCatalog;
use crate::application::editor::SkillEditor;
use crate::domain::draft::SkillDraft;
use crate::domain::error::SkillError;
use crate::domain::skill::SkillTier;
use std::sync::Arc;

fn draft(name: &str, body: &str) -> SkillDraft {
    SkillDraft {
        name: name.into(),
        description: "Plans a dinner menu".into(),
        body: body.into(),
        enabled: true,
    }
}

#[test]
fn an_edit_reaches_the_model_and_keeps_foreign_frontmatter() {
    let workspace = tempfile::tempdir().unwrap();
    let catalog = Arc::new(SkillCatalog::new(
        Some(workspace.path().to_path_buf()),
        None,
    ));
    let editor = SkillEditor::new(catalog.clone());

    editor
        .create(draft("menu", "Ask about allergies."))
        .unwrap();
    let file = workspace.path().join("menu/SKILL.md");
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, text.replace("---\n\n", "license: MIT\n---\n\n")).unwrap();

    let mut renamed = draft("dinner-menu", "Ask about allergies first.");
    renamed.enabled = false;
    editor.update("menu", renamed).unwrap();
    let text = std::fs::read_to_string(workspace.path().join("dinner-menu/SKILL.md")).unwrap();
    assert!(text.contains("license: MIT"), "{text}");
    assert!(matches!(
        catalog.read("dinner-menu"),
        Err(SkillError::Disabled(_))
    ));

    editor
        .update("dinner-menu", draft("dinner-menu", "Ask twice."))
        .unwrap();
    assert_eq!(catalog.read("dinner-menu").unwrap().body, "Ask twice.");
    assert!(catalog.read("menu").is_err());
}

#[test]
fn invalid_drafts_and_builtins_are_refused_and_a_copy_overrides() {
    let workspace = tempfile::tempdir().unwrap();
    let catalog = Arc::new(SkillCatalog::new(
        Some(workspace.path().to_path_buf()),
        None,
    ));
    let editor = SkillEditor::new(catalog.clone());

    assert!(matches!(
        editor.create(draft("bad_name", "x")),
        Err(SkillError::InvalidName(_))
    ));
    assert!(matches!(
        editor.create(draft("ok", "  ")),
        Err(SkillError::Invalid(_))
    ));
    assert!(matches!(
        editor.update("skill-creator", draft("skill-creator", "x")),
        Err(SkillError::NotEditable(_))
    ));
    assert!(matches!(
        editor.create(draft("skill-creator", "x")),
        Err(SkillError::Exists(_))
    ));

    editor.copy("skill-creator", None).unwrap();
    let copy = catalog.find("skill-creator").unwrap();
    assert_eq!(copy.meta.tier, SkillTier::Workspace);
    editor.delete("skill-creator").unwrap();
    assert_eq!(
        catalog.find("skill-creator").unwrap().meta.tier,
        SkillTier::Builtin
    );
}
