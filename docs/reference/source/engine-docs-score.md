# score in engine/src/docs.rs

[Documentation](../README.md) · Source reference

How well one part of a page answers the question. None if it is about something else.

## Signature

```
fn score(name: &str, title: &str, lead: bool, low: &str, terms: &[String], lang: Option<&str>) -> Option<f32>
```

## Source

```
fn score(name: &str, title: &str, lead: bool, low: &str, terms: &[String], lang: Option<&str>) -> Option<f32> {
    let counts: Vec<usize> = terms.iter().map(|t| count(low, t)).collect();
    let hit = counts.iter().filter(|c| **c > 0).count();
    if hit == 0 || hit * 2 < terms.len() { return None; }
    let title = title.to_lowercase();
    let last = title.rsplit(": ").next().unwrap_or("");
    let split = |t: &str| -> Vec<String> { t.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| !w.is_empty()).map(stem).collect() };
    let (all, own) = (split(&title), split(last));
    // The heading itself says more than the title of the page it is on.
    let named: f32 = terms.iter().map(|t| if own.contains(t) { 1.0 } else if own.iter().any(|w| same(t).contains(&w.as_str())) { 0.7 } else if all.contains(t) { 0.5 } else { 0.0 }).sum();
    // "read file" is also the heading readFile.
    let joined = terms.concat();
    let named = if terms.len() > 1 && own.iter().any(|w| *w == joined) { terms.len() as f32 } else { named };
    let own: Vec<_> = own.iter().filter(|w| !matches!(w.as_str(), "a" | "an" | "the" | "of" | "to" | "with" | "and" | "in")).collect();
    let exact = (named / own.len().max(1) as f32).min(1.0);
    let mut path = name.split('/');
    let top = path.next().unwrap_or("");
    let place = match lang { Some(l) if l == top => 3.0, Some(l) if related(l, top) => 1.0, Some(l) if l == "nodejs" && top == "javascript" => 0.0, Some(_) if MANUALS.contains(&top) => return None, _ => 0.0 };
    // To learn something, the tutorial and the language reference come before the special parts.
    let kind = match path.next().unwrap_or("") {
        "tutorial" | "book" | "examples" | "guide" | "statements" | "handbook-v2" | "learn" | "specification" => 2.0, "reference" | "operators" | "guidelines" | "effective-go" => 1.5,
        "c-api" | "compiler" | "clang" | "extending" => -2.0, "errors" | "checks" | "mistakes" | "rules" | "faq" | "howto" => -0.5, _ => 0.5,
    };
    let often: f32 = counts.iter().map(|c| (1.0 + *c as f32).ln().min(2.5)).sum::<f32>() / terms.len() as f32;
    // The start of a page on the subject comes before a part of one. Long pages are kept in
    // several files, and those have the name of the whole page in front of a ": ".
    let start = if lead && named > 0.0 { 1.5 } else { 0.0 };
    Some(start + hit as f32 / terms.len() as f32 * 3.0 + named * 2.0 + exact * 3.0 + often + place + kind)
}
```

## Called from

- [engine/src/docs.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs)

[engine/src/docs.rs, lines 135 to 163](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs#L135-L163)

## See also

- [engine/src/docs.rs](../source/engine-docs.md)
