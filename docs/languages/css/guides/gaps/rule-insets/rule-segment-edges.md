# Defining rule insets: Rule segment edges

When a segment abuts a gap, by default the segment ends at the edge of that gap without crossing into it. Segments that abut the container's edge are drawn up to the edge of the container's [content box](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/box-edge#content-box). You can inset or outset the edges of every rule segment.

### Junction and cap edges

There are two different segment endpoint types: **junction** and **cap**. When a rule breaks into segments, the endpoint type depends on whether it meets other rule segments at the gap edge it ends at. Rules intersect at interior _junctions_.

Segment endpoints at gap junctions where other segments are present are _junction_ endpoints.

```html
<div id="container">
  <i>A</i>
  <i>B</i>
  <i>C</i>
  <i>D</i>
  <i>E</i>
  <i>F</i>
  <i>G</i>
  <i>H</i>
  <i>I</i>
  <i>J</i>
  <i>K</i>
  <i>L</i>
  <i>M</i>
  <i>N</i>
  <i>O</i>
  <i>P</i>
  <i>Q</i>

  <i id="x">X</i>
  <i id="y">Y</i>
  <i id="z">Z</i>
  <i id="bang">!</i>
</div>
```

```css
#container {
  display: grid;
  grid-template-columns: repeat(7, 1fr);
  rule: solid thick magenta;
  column-rule-color: rebeccapurple;
  gap: 1em;
  rule-break: intersection;
  rule-overlap: column-over-row;
  rule-visibility-items: between;
  border: 1px solid rebeccapurple;
  overflow: visible;
  margin: 1em;
}
#container i {
  padding: 8px;
  border: 1px dashed;
}
#x {
  grid-column: 3 / 4;
  grid-row: 4 / 5;
}
#y {
  grid-column: 4 / 5;
  grid-row: 4 / 5;
}
#z {
  grid-column: 5 / 6;
  grid-row: 4 / 5;
}
#bang {
  grid-column: 6 / 7;
  grid-row: 4 / 5;
}

@supports not (rule-inset: 10px) {
  body::before {
    content: "Your browser doesn't support the rule-inset properties ";
  }
}
```

```html
<p>
  <label
    >Change the <code>rule-inset-junction</code> value:
    <input type="range" min="-20" max="20" id="v" data-unit="px"
  /></label>
  <output></output>
</p>
```

```html
<p>
  <label
    >Change the <code>rule-inset-cap</code> value:
    <input type="range" min="-20" max="20" id="v" data-unit="px"
  /></label>
  <output></output>
</p>
```

```html
<p>
  <label
    >Change the <code>rule-inset-start</code> value:
    <input type="range" min="-20" max="20" id="v" data-unit="px"
  /></label>
  <output></output>
</p>
```

```html
<p>
  <label
    >Change the <code>rule-inset-end</code> value:
    <input type="range" min="-20" max="20" id="v" data-unit="px"
  /></label>
  <output></output>
</p>
```

```html
<p>
  <label
    >Change the <code>rule-inset</code> value:
    <input type="range" min="-20" max="20" id="v" data-unit="px"
  /></label>
  <output></output>
</p>
```

```html
<p>
  <label
    >Change the <code>rule-inset</code> value:
    <input type="range" min="-50" max="50" step="5" id="v" data-unit="%"
  /></label>
  <output></output>
</p>
```

```js
const inset = document.getElementById("v");
const container = document.getElementById("container");
const o = document.querySelector("output");

function magic() {
  const val = `${inset.value}${inset.dataset["unit"]}`;
  o.innerText = val;
  return val;
}
```

```js
inset.addEventListener("input", () => {
  container.style.ruleInsetJunction = magic();
});
```

```js
inset.addEventListener("input", () => {
  container.style.ruleInsetCap = magic();
});
```

```js
inset.addEventListener("input", () => {
  container.style.ruleInsetStart = magic();
});
```

```js
inset.addEventListener("input", () => {
  container.style.ruleInsetEnd = magic();
});
```

```js
inset.addEventListener("input", () => {
  container.style.ruleInset = magic();
});
```

Change the value of the `rule-inset-junction` shorthand property to visualize the segment junction edges:

Segment endpoints that are not junction endpoints, including endpoints at the container's inline and block edges and at intersections where the `rule-visibility-items` property has prevented additional segments from being painted, are _cap_ endpoints. If a rule spans the entire width or height of the container and isn't broken, both endpoints are _cap_ endpoints.

An endpoint located at the container's edge is always a _cap_ endpoint. All endpoints at interior gap junctions are _junction_ endpoints unless no other segments are present at that junction, which only occurs if rules are not drawn due to [setting the `rule-visibility-items`](#controlling-rule-visibility) shorthand or component properties.

Change the value of the `rule-inset-cap` shorthand property to visualize the segment cap endpoints:

### Start and end edges

Each rule or rule segment has two edges: a **start** and an **end**.

For column rules and column rule segments, the _start_ of the segment is at the top edge, and the _end_ is at the bottom. For continuous column rules, a _cap-start_ endpoint is at the top edge of the container, and a _cap-end_ endpoint is at the bottom. When a column rule segment's top or bottom endpoint is at an interior junction where other rule segments are present, those endpoints are _junction-start_ and _junction-end_ endpoints, respectively. If no other rule is present at the interior junction, it is a _cap-start_ or _cap-end_ endpoint, not a junction endpoint.

For row rules and row rule segments, whether the _start_ endpoint is at the left or right edge depends on the writing mode. In left-to-right languages, like English, the _start_ is the left edge and the _end_ is the right edge. In right-to-left languages, like Arabic and Hebrew, the _start_ is the right edge, and the _end_ is the left edge. When a row rule segment starts or ends at an interior junction with other rule segments, those endpoints are _cap-start_ and _cap-end_, respectively. Column rule segment endpoints at interior junctions with no other rule segments are either _cap-start_ or _cap-end_.

Change the value of the `rule-inset-start` shorthand property to visualize the segment start endpoints:

Change the value of the `rule-inset-end` shorthand property to visualize the segment end endpoints:

You'll never find a _junction_ endpoint abutting the container's start or end edge; those are always _cap_ endpoints.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Gaps/Rule_insets. Licence: CC BY-SA 2.5, code examples CC0.
