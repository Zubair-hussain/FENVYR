# What happens when you call one

[Documentation](../README.md) · Skills

1. The first call downloads one text file, the `SKILL.md`, from GitHub. GitHub sees that download, as with any page you open. Your question and your code are not in it.
2. The file is kept in `~/.fenvyr/skills`, so later calls work without the internet. Delete the folder to remove the saved skills.
3. The text goes to the model you use, together with your request.

Every skill is fixed to one exact commit. If its author changes it later, nothing changes for you until this list is checked again.

[Source of this page: docs/SKILLS.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/SKILLS.md)
