# CSS gaps and gap decoration property overview: Splitting rules into segments

In grid and multi-column layouts, rules stretch across the container's entire block and inline dimensions by default. The `*-rule-break` properties enable splitting lines that span across multiple rows or columns into multiple segments. You can set the behavior for breaking rule lines at every intersection using the following properties:

- `column-rule-break`: The keywords `none`, `normal`, or `intersection`, specifying whether the column rules break across row gaps or run continuously.
- `row-rule-break`: The keywords `none`, `normal`, or `intersection`, specifying whether the row rules break across column gaps or run continuously.
- `rule-break`: Sets `column-rule-break` and `row-rule-break` to the same value.

Expanding on the first example, here we've split the row rules into separate segments at column gaps while keeping the column rules continuous:

```css
.grid {
  column-rule-break: none;
  row-rule-break: intersection;
}
```

```css
@supports not (rule-break: intersection) {
  body::before {
    content: "Your browser doesn't support the rule-break properties ";
  }
}
```

By default, when the lines are set to break, internal segments end at the edge of the gap without crossing into it, while segments that abut the container's edge are drawn up to the edge of the container's [content box](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/box-edge#content-box).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Gaps/Overview. Licence: CC BY-SA 2.5, code examples CC0.
