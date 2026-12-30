# `<u>` HTML unarticulated annotation (underline) element: Usage notes

Along with other pure styling elements, the original HTML Underline (`<u>`) element was deprecated in HTML 4; however, `<u>` was restored in HTML 5 with a new, semantic, meaning: to mark text as having some form of non-textual annotation applied.

> [!NOTE]
> Avoid using the `<u>` element with its default styling (of underlined text) in such a way as to be confused with a hyperlink, which is also underlined by default.

### Use cases

Valid use cases for the `<u>` element include annotating spelling errors, applying a [proper name mark](https://en.wikipedia.org/wiki/Proper_name_mark) to denote proper names in Chinese text, and other forms of annotation.

You should _not_ use `<u>` to underline text for presentation purposes, or to denote titles of books.

### Other elements to consider using

In most cases, you should use an element other than `<u>`, such as:

- `<em>` to denote stress emphasis
- `<b>` to draw attention to text
- `<mark>` to mark key words or phrases
- `<strong>` to indicate that text has strong importance
- `<cite>` to mark the titles of books or other publications
- `<i>` to denote technical terms, transliterations, thoughts, or names of vessels in Western texts

To provide textual annotations (as opposed to the non-textual annotations created with `<u>`), use the `<ruby>` element.

To apply an underlined appearance without any semantic meaning, use the `text-decoration` property's value `underline`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/u. Licence: CC BY-SA 2.5, code examples CC0.
