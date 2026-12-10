//! Skills shipped inside the binary.

/// `(directory name, SKILL.md)` of each builtin skill.
pub const BUILTIN: &[(&str, &str)] = &[(
    "skill-creator",
    include_str!("../../builtin/skill-creator/SKILL.md"),
)];
