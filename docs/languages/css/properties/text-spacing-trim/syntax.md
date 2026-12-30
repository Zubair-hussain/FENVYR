# `text-spacing-trim` CSS property: Syntax

```css
/* Keyword values */
text-spacing-trim: normal;
text-spacing-trim: space-all;
text-spacing-trim: space-first;
text-spacing-trim: trim-start;

/* Global values */
text-spacing-trim: inherit;
text-spacing-trim: initial;
text-spacing-trim: revert;
text-spacing-trim: revert-layer;
text-spacing-trim: unset;
```

### Values

- `<spacing-trim>`
  - : Defines the different spacing trim options. Available values are:
    - `normal`
      - : Sets CJK full-width opening punctuation characters to be full-width at the start of each line. Sets CJK full-width closing punctuation characters to be full-width at the end of each line, or half-width if they do not fit on the line before justification. [Collapses spacing](#full-width_punctuation_collapsing) between punctuation characters.
    - `space-all`
      - : All CJK full-width punctuation characters are set to be full-width.
    - `space-first`
      - : Behaves as `normal`, except that CJK full-width opening punctuation characters are set to be full-width at the start of the first line of the text's block container, and the start of every subsequent line coming after an explicit line break such as a newline character.
    - `trim-start`
      - : Behaves as `normal`, except that CJK full-width opening punctuation characters are set to be half-width at the start of each line.

    > [!NOTE]
    > The [CSS Text](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Text) module also defines `trim-both`, `trim-all`, and `auto` values. However, these are not currently implemented in any browser.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/text-spacing-trim. Licence: CC BY-SA 2.5, code examples CC0.
