# CSS gaps and gap decoration property overview: Controlling rule visibility

You can define whether rule segments are painted in portions of gaps adjacent to empty areas.

In this example, note how no rule segments are painted alongside the empty grid areas.

```css
.grid {
  rule-visibility-items: between;
}
```

```css
@supports not (rule-visibility-items: between) {
  body::before {
    content: "Your browser doesn't support the rule-visibility-items property.";
  }
}
```

```html
<div class="grid">
  <div>1</div>
  <div>2</div>
  <div>3</div>
  <div>4</div>
  <div>5</div>
  <div>6</div>
  <div>7</div>
</div>
```

The following properties control whether rule segments are painted next to empty areas:

- `column-rule-visibility-items`: Specifies where segments of column rules that are set to break should be painted: in all column gaps, only where at least one column area adjacent to the gap has an item, or only where both column areas adjacent to the gap have an item. Valid values include the `all`, `around`, `between`, and `normal` keywords.
- `row-rule-visibility-items`: The same as `column-rule-visibility-items`, but for row rule segments.
- `rule-visibility-items`: Sets the `column-rule-visibility-items` and `row-rule-visibility-items` properties to the same value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Gaps/Overview. Licence: CC BY-SA 2.5, code examples CC0.
