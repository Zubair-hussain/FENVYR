# read in engine/src/skill.rs

[Documentation](../README.md) · Source reference

The instructions of a skill. Goes to GitHub the first time only.

## Signature

```
pub fn read(r: &Repo, s: &Skill, progress: &dyn Fn(&str)) -> Result<String>
```

## Source

```
pub fn read(r: &Repo, s: &Skill, progress: &dyn Fn(&str)) -> Result<String> {
    let file = saved(r, s);
    if let Ok(t) = std::fs::read_to_string(&file) { return Ok(body(&t)); }
    progress(&format!("downloading the skill {} from github.com/{}", s.name(), r.repo));
    let curl = which("curl").context("curl is needed to download a skill. Install it with your package manager")?;
    let dir = app_dir();
    std::fs::create_dir_all(&dir)?;
    let url = format!("https://raw.githubusercontent.com/{}/{}/{}", r.repo, r.commit, s.path.replace(' ', "%20"));
    // `-q` must come first: it leaves your own curl settings out.
    let o = run(Command::new(curl).args(["-q", "--silent", "--show-error", "--fail", "--proto", "=https", "--max-time", "30", "--max-filesize", &LARGEST.to_string(), &url]), &dir, None, Duration::from_secs(40))?;
    if !o.ok { bail!("the skill could not be downloaded from github.com/{}: {}", r.repo, o.stderr.trim().lines().last().unwrap_or("no answer")); }
    let text = body(&o.stdout);
    if text.is_empty() || o.stdout.len() > LARGEST { bail!("the skill {} is empty or too large", s.name()); }
    std::fs::create_dir_all(file.parent().unwrap())?;
    std::fs::write(&file, &o.stdout)?;
    Ok(text)
}
```

[engine/src/skill.rs, lines 81 to 97](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs#L81-L97)

## See also

- [engine/src/skill.rs](../source/engine-skill.md)
