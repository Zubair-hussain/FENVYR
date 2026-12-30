# `quotes` CSS property: Syntax

```css
/* Keyword values */
quotes: none;
quotes: auto;
quotes: match-parent;

/* <string> values */
quotes: "«" "»"; /* Set open-quote and close-quote to use French quotation marks */
quotes: "«" "»" "‹" "›"; /* Set two levels of quotation marks */

/* Global values */
quotes: inherit;
quotes: initial;
quotes: revert;
quotes: revert-layer;
quotes: unset;
```

### Values

This property is specified as one of the following keywords or a space-separated list of `<string>` values:

- `none`
  - : Specifies that the `open-quote` and `close-quote` values of the `content` property produce no quotation marks, as if `no-open-quote` and `no-close-quote` were set, respectively.
- `auto`
  - : Specifies that typographically appropriate quotation marks for the inherited language (i.e., via the [`lang`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/lang) attribute set on the parent or other ancestor) should be used. This is the default value.
- `match-parent`
  - : Specifies that the quotation marks from the same set of quotation-mark pairs as its parent element should be used, even if the element's language differs from its parent's. The specific pair of opening and closing quotation marks used depends on the quote's nesting level.
- `&lt;string&gt;`
  - : Specifies one or more pairs of quotation marks, as a space-separated list of string pairs, such as `"«" "»" "‹" "›"`. Each quotation mark is a string wrapped in double (`"`) or single (`'`) quotes, and can be empty (`""`). In each pair, the first string is used as the `open-quote` value and the second as the `close-quote` value. The list must contain an even number of strings and can't include keywords; otherwise, the declaration is invalid.

    The first pair represents the quotation's outer level. The second pair, if present, represents the first nested level. The next pair is used for doubly nested levels, and so on. If the depth of quote nesting is greater than the number of pairs, the last pair in the `quotes` value is repeated.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/quotes. Licence: CC BY-SA 2.5, code examples CC0.
