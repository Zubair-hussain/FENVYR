# Defining rule insets: Splitting rules into segments

The `*-rule-break` properties enable splitting lines that span across multiple rows or columns into multiple segments. You can set the behavior for breaking rule lines at every intersection using the following properties:

- `column-rule-break`: The keywords `none`, `normal`, or `intersection` specify whether the column rules break across row gaps or run continuously.
- `row-rule-break`: Specifies whether the row rules break across column gaps or run continuously; accepts the same values as `column-rule-break`.
- `rule-break`: Sets `column-rule-break` and `row-rule-break` to the same value.

In this demonstration, you can split the row or column rules (or both) into separate segments at column and row gap intersections, or keep the rules continuous.

```css
.grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  grid-auto-rows: 60px;
  padding: 1rem;

  gap: 1.5rem;
  column-rule: thick solid darkviolet;
  row-rule: thick solid lime;
}
```

```css
.grid {
  outline: 2px solid;
  margin: 1rem;
  font-family: monospace;
  font-size: 1.5em;
  background: #efefef;
}
.grid > div {
  outline: 1px solid;
  align-items: center;
  justify-content: center;
  display: flex;
  background: #e0e0e0;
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
</div>
```

```html
<fieldset>
  <legend>Change the rule-break values</legend>
  <label for="crb">column-rule-break</label>
  <select id="crb">
    <option selected>none</option>
    <option>normal</option>
    <option>intersection</option>
  </select>
  <label for="rrb">row-rule-break</label>
  <select id="rrb">
    <option>none</option>
    <option>normal</option>
    <option selected>intersection</option>
  </select>
</fieldset>
```

```css
.grid {
  column-rule-break: none;
  row-rule-break: intersection;
}
```

```css
body:has(#crb option:nth-of-type(2):checked) .grid {
  column-rule-break: normal;
}
body:has(#crb option:nth-of-type(3):checked) .grid {
  column-rule-break: intersection;
}
body:has(#rrb option:nth-of-type(1):checked) .grid {
  row-rule-break: none;
}
body:has(#rrb option:nth-of-type(2):checked) .grid {
  row-rule-break: normal;
}
fieldset {
  margin: calc(1em - 1px);
}
label,
option {
  font-family: monospace;
}
```

```css
@supports not (rule-break: intersection) {
  body::before {
    content: "Your browser doesn't support the rule-break properties ";
  }
}
```

Try changing the `column-rule-break` and `row-rule-break` properties. The boxes in the demo are laid out using CSS Grid. In this case, the default `normal` keyword behaves as `none`, which causes the gap rules to overlap. Setting `intersection` breaks the lines into segments.

The `normal` keyword also behaves as `none` when applied to gaps in flex containers. However, it behaves as `intersection` in multi-column layouts.

The ends of each rule or rule segment can be inset or outset. The rest of this guide describes the different end edges and how to control them.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Gaps/Rule_insets. Licence: CC BY-SA 2.5, code examples CC0.
