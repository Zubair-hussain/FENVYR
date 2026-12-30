# Attribute selectors: Syntax

```css
/* <a> elements with a title attribute */
a[title] {
  color: purple;
}

/* <a> elements with an href matching "https://example.org" */
a[href="https://example.org"] {
  color: green;
}

/* <a> elements with an href containing "example" */
a[href*="example"] {
  font-size: 2em;
}

/* <a> elements with an href ending ".org", case-insensitive */
a[href$=".org" i] {
  font-style: italic;
}

/* <a> elements whose class attribute contains the word "logo" */
a[class~="logo"] {
  padding: 2px;
}
```

- `[attr]`
  - : Represents elements with an attribute name of _attr_.
- `[attr=value]`
  - : Represents elements with an attribute name of _attr_ whose value is exactly _value_.
- `[attr~=value]`
  - : Represents elements with an attribute name of _attr_ whose value is a whitespace-separated list of words, one of which is exactly _value_.
- `[attr|=value]`
  - : Represents elements with an attribute name of _attr_ whose value can be exactly _value_ or can begin with _value_ immediately followed by a hyphen, `-` (U+002D). It is often used for language subcode matches.
- `[attr^=value]`
  - : Represents elements with an attribute name of _attr_ whose value is prefixed (preceded) by _value_.
- `[attr$=value]`
  - : Represents elements with an attribute name of _attr_ whose value is suffixed (followed) by _value_.
- `[attr*=value]`
  - : Represents elements with an attribute name of _attr_ whose value contains at least one occurrence of _value_ within the string.
- `[attr operator value i]`
  - : Adding an `i` (or `I`) before the closing bracket causes the value to be compared case-insensitively (for characters within the ASCII range).
- `[attr operator value s]`
  - : Adding an `s` (or `S`) before the closing bracket causes the value to be compared case-sensitively (for characters within the ASCII range).

### Values

- `<attr>`
  - : An `ident`, that is, the unquoted name of the attribute. This can be any valid language-specific attribute (SVG, HTML, XML, etc.), a [`data-*` attribute](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/data-*), or an author-created attribute.
- `<value>`
  - : An `ident` or `string`, representing the attribute value. The value must be quoted if it contains spaces or special characters.
- `s` or `i`
  - : Case sensitivity or insensitivity flag. If included before the closing bracket (`]`), makes the value case sensitive or insensitive, irrespective of the markup language.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/Attribute_selectors. Licence: CC BY-SA 2.5, code examples CC0.
