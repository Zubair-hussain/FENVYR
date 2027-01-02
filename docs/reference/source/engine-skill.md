# engine/src/skill.rs: source of Fenvyr

[Documentation](../README.md) · Source files

Skills: instructions that other people wrote for Claude Code and Codex, called with /name.  The program contains a list of popular repositories and not their texts. The first call of a skill downloads its SKILL.md from GitHub, and later calls read the saved copy. The list names one exact commit of every repository, so a change made there later has no effect until the list itself is checked again (scripts/build_skills.py).  A skill is only ever text for the model. Its scripts, hooks and tools are not downloaded and never run.

## Functions

- [`name`](../source/engine-skill-name.md) 
- [`find`](../source/engine-skill-find.md) `frontend-design`, or `anthropics:frontend-design` when several repositories have one.
- [`saved`](../source/engine-skill-saved.md) 
- [`shown`](../source/engine-skill-shown.md) 
- [`list`](../source/engine-skill-list.md) Without words: the repositories. With words: one repository, or the skills that fit.
- [`is_repo`](../source/engine-skill-is-repo.md) 
- [`page`](../source/engine-skill-page.md) 
- [`read`](../source/engine-skill-read.md) The instructions of a skill. Goes to GitHub the first time only.
- [`body`](../source/engine-skill-body.md) The text below the header between two lines of dashes.
- [`prompt`](../source/engine-skill-prompt.md) What the model is told: the skill, then the request. Says whether the skill was cut.

[engine/src/skill.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs)
