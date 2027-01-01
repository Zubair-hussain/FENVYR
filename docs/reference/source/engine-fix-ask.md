# ask in engine/src/fix.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn ask(&self, t: &Diagnostic, goal: &Goal, text: &str, lang: Lang, w: Window, context: bool, turns: usize) -> Result<(String, String, String)>
```

## Source

````
    fn ask(&self, t: &Diagnostic, goal: &Goal, text: &str, lang: Lang, w: Window, context: bool, turns: usize) -> Result<(String, String, String)> {
        let model = self.model.context("no model")?;
        let lines: Vec<&str> = text.split('\n').collect();
        let crlf = lines.first().is_some_and(|l| l.ends_with('\r'));
        let old: Vec<&str> = lines[w.start..w.end].iter().map(|l| l.trim_end_matches('\r')).collect();
        let mut prompt = format!("File: {}\nProblem on line {}: {}\n", t.file, t.line, t.message);
        if !t.text.is_empty() { prompt += &format!("That line is: {}\n", t.text.trim()); }
        if !t.help.is_empty() { prompt += &format!("Hint: {}\n", t.help.chars().take(500).collect::<String>()); }
        if context {
            for d in docs::guide(&format!("{} {}", t.code, t.message), Some(lang.name())).iter().take(1) { prompt += &format!("How to fix this kind of problem: {}\n", d.body); }
            let defs = self.definitions(t, &old.join("\n"));
            if !defs.is_empty() { prompt += &format!("\nRelated definitions from this project, for reference only:\n```{}\n{defs}```\n", lang.name()); }
        }
        prompt += &format!("\nLines {} to {} of the file:\n```{}\n{}\n```\n\n{}", w.start + 1, w.end, lang.name(), old.join("\n"),
            if turns > 1 { "First explain in one or two sentences what these lines do wrong, using the actual values from the problem. Then give the corrected version of exactly these lines in one code block. The code must change." }
            else { "Reply with the corrected version of exactly these lines in one code block. Change only what the problem needs." });
        let mut chat = vec![
            ("system", format!("You repair {} code. {} You never delete working code, never add placeholder comments, and never silence an error instead of fixing it.", lang.name(), if turns > 1 { "You reason briefly, then give exactly one code block." } else { "You reply with one code block and nothing else." })),
            ("user", prompt),
        ];
        let max = (old.join("\n").len() * 2 / 3 + if turns > 1 { 600 } else { 300 }).min(3000);
        let mut last = anyhow::anyhow!("the model gave no answer");
        for turn in 0..turns {
            let heat = [0.0, 0.3, 0.6][turn.min(2)];
            if turn > 0 { (self.progress)(&format!("trying again, {} of 3", turn + 1)); }
            // The first try of the loop starts warmer than the methods before it,
            // which already gave the same model's single best guess.
            let (reply, _) = model.chat(&chat, if turns > 1 { heat + 0.2 } else { heat }, max, self.cancel, &mut |_| {})?;
            if std::env::var_os("FENVYR_DEBUG").is_some() { eprintln!("--- prompt\n{}\n--- reply\n{reply}", chat.last().map_or("", |c| &c.1)); }
            let res = (|| {
                let code = code_block(&reply).context("the model's answer was cut off")?;
                let new = reindent(&old, &code);
                guard(&old, &new)?;
                let eol = if crlf { "\r\n" } else { "\n" };
                let mut all: Vec<String> = lines[..w.start].iter().map(|l| l.trim_end_matches('\r').to_string()).collect();
                all.extend(new);
                all.extend(lines[w.end..].iter().map(|l| l.trim_end_matches('\r').to_string()));
                let mut whole = all.join(eol);
                if lang == Lang::Go { whole = go_imports(&whole, eol); }
                self.try_change(t, goal, vec![(t.file.clone(), text.as_bytes().to_vec(), whole.into_bytes())], Some(&w))
            })();
            match res {
                Ok(r) => return Ok(r),
                Err(e) => {
                    chat.push(("assistant", reply));
                    chat.push(("user", if format!("{e:#}").contains("changed nothing") { format!("You gave back the same code, and that code is wrong: {}\nName the exact expression that gives the wrong result, work out by hand what it should be, then give the lines with that expression changed, in one code block.", t.message.lines().next().unwrap_or("")) }
                        else { format!("That did not work: {e:#}\nSay what is still wrong, then give a different corrected version of the same lines, in one code block.") }));
                    if chat.iter().map(|c| c.1.len()).sum::<usize>() > 16000 { chat.drain(2..chat.len() - 2); }
                    last = e;
                }
            }
        }
        Err(last)
    }
````

[engine/src/fix.rs, lines 131 to 184](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L131-L184)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
