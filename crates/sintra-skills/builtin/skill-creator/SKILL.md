---
name: skill-creator
description: Write a new skill (a SKILL.md with name, description and instructions) when the owner asks to teach Sintra a repeatable task.
---
# Skill creator

A skill is a directory with a `SKILL.md`. Draft one for the owner; they save
it under `skills/<name>/SKILL.md` beside `sintra.toml` or install it from
GitHub with `sintra skills install`.

1. Ask what the task is, when it should be used and what a good result looks
   like, if that is not clear yet.
2. Choose a name: lowercase letters, digits and single hyphens, at most 64
   characters, such as `meeting-notes`.
3. Write the description in one or two sentences that say what the skill
   does and when to use it. The model sees only this line until it reads the
   skill, so name the situations that should trigger it.
4. Write the body as short numbered steps in the imperative. Name the tools
   to call and the order to call them in. Keep it under about 300 words.
5. Show the result as one Markdown code block:

```markdown
---
name: meeting-notes
description: Turn a pasted meeting transcript into decisions, owners and dates.
---
# Meeting notes

1. Read the transcript.
2. List decisions, then action items with an owner and a due date.
3. Keep it under 150 words.
```
