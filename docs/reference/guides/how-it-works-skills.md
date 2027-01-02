# Skills

[Documentation](../README.md) · How it works

`engine/src/skill.rs` calls skills that were written for Claude Code and Codex. The program contains `skills/catalog.json`: names, short descriptions and one exact commit for each repository, but no texts. The first call downloads one `SKILL.md` from that commit on GitHub with curl and keeps it in `~/.fenvyr/skills`. The request holds the address of the file and nothing of yours. The text is only given to the model: scripts, hooks and tools of a skill are not downloaded or run. `scripts/build_skills.py` makes the catalog and [the list of skills](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/SKILLS.md).

[Source of this page: docs/HOW_IT_WORKS.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/HOW_IT_WORKS.md)
