# CSS gaps and gap decoration property overview: Controlling rule overlap

If row and column rules are continuous, they overlap where they cross, at the junction intersections. Rules split into segments also overlap when their junction insets are set to `overlap-join`. Negative insets may also cause rule segments to overlap, depending on the gap size, the rule size, and the inset value. You can control whether row rules are painted over column rules, or vice versa, using the `rule-overlap` property.

Expanding on the first example on this page, we've set the column rules to be painted over the row rules when they intersect.

```css
.grid {
  rule-overlap: column-over-row;
}
```

```css
@supports not (rule-overlap: row-over-column) {
  body::before {
    content: "Your browser doesn't support the rule-overlap property ";
  }
}
```

- `rule-overlap`: Sets the paint order where row rules and column rules overlap as either the keyword `row-over-column` or `column-over-row`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Gaps/Overview. Licence: CC BY-SA 2.5, code examples CC0.
