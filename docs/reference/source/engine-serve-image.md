# image in engine/src/serve.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn image(&mut self, p: &Value, text: &str, from: &[PathBuf], emit: Emit) -> Result<Value>
```

## Source

```
    fn image(&mut self, p: &Value, text: &str, from: &[PathBuf], emit: Emit) -> Result<Value> {
        let start = Instant::now();
        let k = create::kit()?;
        // Both models do not fit on a small graphics card at once.
        if self.model.take().is_some() { create::settle(); }
        let size = match from.first() { Some(f) => create::edit_size(f)?, None => create::size(p["shape"].as_str().unwrap_or_else(|| create::shape_in(text)))? };
        let four_k = p["four_k"] == true || (from.is_empty() && regex::Regex::new(r"(?i)\b4k\b").unwrap().is_match(text));
        let seed = p["seed"].as_i64().unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.subsec_nanos() as i64));
        let out = create::name_for(text, "png")?;
        create::draw(&k, &create::Drawing { prompt: text, size, from, seed, four_k }, &out, &self.cancel, &|s| emit("progress", json!(s)))?;
        let (w, h) = create::dimensions(&out)?;
        Ok(json!({ "file": out, "name": out.file_name().map(|n| n.to_string_lossy()), "width": w, "height": h, "seed": seed, "seconds": start.elapsed().as_secs_f64(), "from": from.first(), "as": "image" }))
    }
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/serve.rs, lines 278 to 290](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L278-L290)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
