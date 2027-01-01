# engine/src/docs.rs: source of Fenvyr

[Documentation](../README.md) · Source files

Offline documentation. Five sources, none of them the internet: the built-in error guide, the compiler&#x27;s own manual, `go doc`, the packed language manuals, and any folder the user adds.

## Functions

- [`related`](../source/engine-docs-related.md) 
- [`guide`](../source/engine-docs-guide.md) Guide entries whose key appears in the error text, best match first.
- [`lookup`](../source/engine-docs-lookup.md) Everything known about an error or a name such as `E0382` or `fmt.Println`.
- [`beside_code`](../source/engine-docs-beside-code.md) The same for a question about the user&#x27;s own code. &quot;What does the light function do?&quot; is not about CSS, so the manuals…
- [`for_line`](../source/engine-docs-for-line.md) For one line of code: a word such as `css` in it is no question about CSS.
- [`names_a_language`](../source/engine-docs-names-a-language.md) 
- [`find`](../source/engine-docs-find.md) 
- [`shipped`](../source/engine-docs-shipped.md) The manuals that came with the program, next to it in docs/manuals.pack.
- [`docs_dir`](../source/engine-docs-docs-dir.md) 
- [`add`](../source/engine-docs-add.md) Copies Markdown and text files into the offline library.
- [`meant`](../source/engine-docs-meant.md) The language a question is about: its own words win over the open file.
- [`stem`](../source/engine-docs-stem.md) &quot;loops&quot; and &quot;loop&quot; are the same word here, and so are &quot;dictionaries&quot; and &quot;dictionary&quot;.
- [`same`](../source/engine-docs-same.md) Manuals often use another word than people do.
- [`count`](../source/engine-docs-count.md) How often a word occurs. Short words must stand alone, or &quot;for&quot; is found in &quot;before&quot;.
- [`score`](../source/engine-docs-score.md) How well one part of a page answers the question. None if it is about something else.
- [`sections`](../source/engine-docs-sections.md) The parts of a page. A &quot;#&quot; inside a code block is a comment and not a heading.
- [`user_docs`](../source/engine-docs-user-docs.md) 

[engine/src/docs.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/docs.rs)
