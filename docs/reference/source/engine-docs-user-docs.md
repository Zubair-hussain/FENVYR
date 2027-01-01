# user_docs in engine/src/docs.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn user_docs(query: &str, lang: Option<&str>, limit: usize, manuals: bool) -> Vec<Doc>
```

## Source

```
fn user_docs(query: &str, lang: Option<&str>, limit: usize, manuals: bool) -> Vec<Doc> {
    let mut terms: Vec<String> = vec![];
    let query = query.to_lowercase().replace("c++", "cpp");
    for w in query.split(|c: char| !c.is_alphanumeric() && c != '_') {
        let small = matches!(w, "how" | "the" | "what" | "does" | "why" | "and" | "with" | "are" | "can" | "for" | "this" | "that" | "you" | "use" | "work" | "do" | "is" | "in" | "to" | "an" | "of" | "it" | "my" | "on" | "or" | "be" | "as" | "at" | "by");
        // "for loop" asks for the word itself, "loop for a list" does not.
        if w.len() > 1 && (!small || w == "for" && (query.contains("for loop") || query.contains("for statement"))) && !terms.iter().any(|t| t == w) { terms.push(stem(w)); }
    }
    if terms.is_empty() { return vec![]; }
    let lang = meant(&terms, lang);
    if terms.len() > 1 { terms.retain(|t| meant(std::slice::from_ref(t), None).is_none()); }
    if terms.is_empty() { return vec![]; }
    let own = ignore::WalkBuilder::new(docs_dir()).build().flatten().filter(|e| e.file_type().is_some_and(|t| t.is_file())).map(|e| e.into_path());
    let files: Vec<_> = shipped().filter(|_| manuals).into_iter().chain(own).collect();
    let mut best: Vec<(f32, Doc)> = files.par_iter().flat_map_iter(|e| {
        let Ok(text) = std::fs::read_to_string(e) else { return vec![] };
        let name = e.strip_prefix(docs_dir()).unwrap_or(e).to_string_lossy().replace('\\', "/");
        // A pack holds many pages: a mark, the page's name, then the page.
        let pages: Vec<(&str, &str)> = if name.ends_with(".pack") { text.split('\u{1e}').filter_map(|p| p.split_once('\n')).collect() } else { vec![(name.as_str(), text.as_str())] };
        pages.into_par_iter().flat_map_iter(|(name, page)| {
            let main = page.lines().next().unwrap_or("").trim_start_matches('#').trim();
            sections(page).into_iter().filter_map(|sec| {
                let head = sec.lines().next().unwrap_or("").trim_start_matches('#').trim();
                let title = if head == main || name.contains('.') { head.to_string() } else { format!("{main}: {head}") };
                Some((score(name, &title, head == main && !main.contains(": "), &sec.to_lowercase(), &terms, lang)?, Doc { title: clip(&title), source: name.into(), body: sec.trim().chars().take(1800).collect() }))
            }).collect::<Vec<_>>()
        }).collect::<Vec<_>>()
    }).collect();
    best.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.source.cmp(&b.1.source)));
    // One part from each page, so that the answers differ.
    let mut seen = std::collections::HashSet::new();
    best.into_iter().filter(|b| seen.insert(b.1.source.clone())).take(limit).map(|b| b.1).collect()
}
```

## Called from

- [engine/src/docs.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs)

[engine/src/docs.rs, lines 177 to 209](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs#L177-L209)

## See also

- [engine/src/docs.rs](../source/engine-docs.md)
