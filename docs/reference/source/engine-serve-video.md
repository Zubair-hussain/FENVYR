# video in engine/src/serve.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn video(&mut self, p: &Value, text: &str, emit: Emit) -> Result<Value>
```

## Source

```
    fn video(&mut self, p: &Value, text: &str, emit: Emit) -> Result<Value> {
        let start = Instant::now();
        let progress = |s: &str| emit("progress", json!(s));
        let (text, listed) = create::pictures_in(text);
        static LONG: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?i)\b(\d{1,2})[\s-]*(?:s|sec|secs|seconds?)\b").unwrap());
        let seconds = p["seconds"].as_f64().or_else(|| LONG.captures(text).and_then(|c| c[1].parse().ok())).unwrap_or(15.0);
        if !(4.0..=60.0).contains(&seconds) { bail!("a video can be 4 to 60 seconds long"); }
        let find = |f: &str| [self.root.join(f), create::gallery().join(f)].into_iter().find(|p| p.is_file()).with_context(|| format!("there is no file called {f}"));
        let music = match p["music"].as_str() { Some(m) => Some(find(m)?), None => None };
        let mut shots = vec![];
        if let Some(list) = p["pictures"].as_str().or(listed) {
            for f in list.split(',').map(|f| f.trim()).filter(|f| !f.is_empty()) { shots.push(create::Shot { picture: find(f)?, caption: String::new() }); }
        } else {
            let k = create::kit()?;
            let n = (seconds / 5.0).round().clamp(2.0, 12.0) as usize;
            self.load_for(p, false, emit)?;
            progress("writing the story");
            let schema = json!({ "type": "object", "properties": { "look": { "type": "string" }, "shots": { "type": "array", "minItems": n, "maxItems": n, "items": { "type": "object", "properties": { "picture": { "type": "string" }, "caption": { "type": "string" } }, "required": ["picture", "caption"] } } }, "required": ["look", "shots"] });
            let ask = format!("Plan a short film of exactly {n} shots about: {text}\n\n\"look\" is one visual style shared by every shot (light, colours, medium), in under 20 words. For each shot, \"picture\" describes one still picture in one or two plain sentences: the subject, the place, the light. Repeat what a character or place looks like in every shot, because each picture is drawn separately. Never ask for writing inside a picture. \"caption\" is what appears on screen: at most 8 words. Together the captions tell a small story with a beginning, a turn and an end.");
            let (a, _) = self.model.as_ref().context("no model is loaded")?.chat_with(&[("user", ask)], 0.7, 1500, json!({ "chat_template_kwargs": { "enable_thinking": false }, "seed": -1, "response_format": { "type": "json_schema", "json_schema": { "name": "film", "schema": schema } } }), &self.cancel, &mut |_| {})?;
            let plan: Value = serde_json::from_str(a.trim()).context("the model did not write a usable plan. Try again, or describe the video in more detail")?;
            self.model = None;
            create::settle();
            let look = plan["look"].as_str().unwrap_or("");
            for (i, s) in plan["shots"].as_array().into_iter().flatten().enumerate() {
                let caption = s["caption"].as_str().unwrap_or("").to_string();
                let out = create::name_for(&format!("{text} shot {}", i + 1).split_whitespace().rev().take(6).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" "), "png")?;
                create::draw(&k, &create::Drawing { prompt: &format!("{} {look}", s["picture"].as_str().unwrap_or(text)), size: create::size(p["shape"].as_str().unwrap_or_else(|| create::shape_in(text)))?, from: &[], seed: 7 + i as i64, four_k: false }, &out, &self.cancel, &|m| emit("progress", json!(format!("picture {} of {n}: {m}", i + 1))))?;
                emit("shot", json!({ "name": out.file_name().map(|n| n.to_string_lossy()), "caption": caption }));
                shots.push(create::Shot { picture: out, caption: if p["no_captions"] == true { String::new() } else { caption } });
            }
        }
        let out = create::name_for(text, "mp4")?;
        create::film(&shots, seconds, &out, music.as_deref(), &self.cancel, &progress)?;
        Ok(json!({ "file": out, "name": out.file_name().map(|n| n.to_string_lossy()), "video": true, "length": seconds, "shots": shots.iter().map(|s| json!({ "file": s.picture, "caption": s.caption })).collect::<Vec<_>>(), "seconds": start.elapsed().as_secs_f64(), "as": "video" }))
    }
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/serve.rs, lines 292 to 327](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L292-L327)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
