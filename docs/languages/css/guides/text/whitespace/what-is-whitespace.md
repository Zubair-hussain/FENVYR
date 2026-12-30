# Handling whitespace: What is whitespace?

Whitespace characters consist of different characters in different programming language contexts. [_Document white space characters_](https://drafts.csswg.org/css-text-4/#white-space), as far as the CSS whitespace processing rules are concerned, only include spaces (U+0020), tabs (U+0009), line feeds (LF, U+000A), and carriage returns (CR, U+000D), where CR characters are equivalent to spaces in every regard. These characters allow you to format your code for readability. Much of our source code is full of these whitespace characters, and we tend to remove them only as part of a production build step to reduce file size.

Note that this list does not include non-breaking spaces (U+00A0, `&nbsp;` in HTML). So these characters don't trigger any [collapsing](#collapsing_and_transformation), which is why they are often used to create longer spaces in HTML.

CSS also defines the concept of [_segment breaks_](https://drafts.csswg.org/css-text-4/#segment-break), which in the context of HTML are equivalent to LF characters.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Text/Whitespace. Licence: CC BY-SA 2.5, code examples CC0.
