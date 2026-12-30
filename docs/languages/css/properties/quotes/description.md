# `quotes` CSS property: Description

The `quotes` property specifies the quotation marks (values) used by the `content` property's `open-quote` and `close-quote` keywords. This includes the quotation marks of `<q>` elements, which browsers add using `open-quote` and `close-quote`.

The `quotes` property is relevant when an element or pseudo-element has its `content` property set to a [`<quote>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/content#quote) value.
The most common example is the `<q>` element, because user agents add `content: open-quote` and `content: close-quote` as [generated content](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/content) before and after the element's contents, respectively.

The characters typically used as quotation marks depend on the language. Each language generally has a list of one or more pairs of quotation marks used to enclose quotes and quotes nested within other quotes. The first pair of quotes encloses a quotation. The next pair encloses the quotation nested inside it, and so on.

Which pair of quotes is used depends on the **depth**, or nesting level, of quotes. The _depth_ is the number of occurrences of `open-quote` (or `no-open-quote`) in all generated text before the current occurrence, minus the number of occurrences of closing quotes, either as `close-quote` or `no-close-quote`. If the depth is `0`, the first pair is used; if the depth is `1`, the second pair is used, and so on. If the depth of a quote is greater than the number of quote pairs, the last pair of quotes in the series is used.

Most languages have only two pairs of quotation marks; the first pair for regular quotes and the second pair for nested quotes, no matter how deep the nesting. For example, English uses `“` and `”` around a quotation, and `‘` and `’` around all more deeply nested quotations. German uses `„` and `“`, then `‚` and `‘`, and Japanese uses `「` and `」`, then `『` and `』`.

The `quotes` property is inherited, so a nested quotation uses the same quotation marks as its parent unless you set a different value on it, such as by setting a different `quotes` value within a `q q` selector block. Setting a different value doesn't reset the nesting depth: the pair that is used still depends on how deeply the quotation is nested in the whole document, not on where the new value was set.

### Language-based quotation marks

When `quotes` is set or defaults to `auto` (the initial value), any generated content set to `open-quote` or `close-quote`, such as that set on the `<q>` element, gets quotation marks for the language of its parent element. This language is set by the [`lang`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/lang) attribute of its parent, if present. Otherwise, it is inherited from the nearest ancestor with the `lang` attribute set. The quotation's own `lang` attribute isn't used, because it is customary to quote text with the quotation marks of the surrounding text, not those of the language being quoted. This is why, for example, French text quoted in an English paragraph usually has English quotation marks.

Each nested quotation also gets quotation marks for its parent's language, using the pair for its nesting level. So if a German quotation (`<q lang="de">`) is nested inside a Japanese quotation (`<q lang="ja">`), in a document of any language (`<html lang="en">` as an example), the German quote gets the Japanese second-level quotation marks (`『` and `』`), while the Japanese quote gets the first-level quotation marks of its ancestor.

### Using one set of quotation marks for nested quotations

The `match-parent` value makes an element's `open-quote` and `close-quote` values use the same set of quotation marks as its parent element, whatever the element's language. Nested elements inherit the same set, even if they are in a different language. If the parent's `quotes` value is `auto`, the set is the one for the parent's language. For example, if a Japanese quotation in an English paragraph is set to `match-parent`, a German quotation inside it gets the English second-level quotation marks (`‘` and `’`). If the parent has custom quotation marks, the nested quoted element uses the same set.

### Custom quotation marks

The `<string>` value defines a custom set of quotation marks, with as many pairs as you like. You can define one style of quotation marks across all languages in a document, define different marks for deeper nesting, or even insert content other than quotation marks (see [Text as quotes and empty quotes](#text_as_quotes_and_empty_quotes)).

If you want to use quotation marks based on the language of the quote, apply the `quotes` with custom quotation marks, using the `:lang()` pseudo-class to select quotations in that language:

```css
q:lang(fr) {
  quotes: "«" "»";
}
```

### Removing quotation marks

The `none` value prevents the browser from inserting quotation marks, which is useful if quotation marks are already in the text or if quotations are shown differently. It makes `open-quote` and `close-quote` behave like `no-open-quote` and `no-close-quote` keywords. These values change the nesting level without inserting quotation marks. A first-level quotation with `quotes: none` won't have quotes added via generated content, but it still counts as a nesting level, so any quotation nested inside it with generated quotation marks will get the second-level pair.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/quotes. Licence: CC BY-SA 2.5, code examples CC0.
