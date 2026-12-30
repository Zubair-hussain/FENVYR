# `column-rule-inset` CSS property: Examples

### Basic usage

This example demonstrates setting `column-rule-inset` to inset the all column rule segment endpoints on flex containers to the same value.

#### HTML

The markup includes two `<div>` elements, each containing seven children. The only difference between the two containers is that the second one has an added `column` class.

```html
<h1>Insetting column rule endpoints</h1>
<article>
  <section>
    <h2>flex-direction: row</h2>
    <div class="flexbox">
      <div></div>
      <div></div>
      <div></div>
      <div></div>
      <div></div>
      <div></div>
      <div></div>
    </div>
  </section>
  <section>
    <h2>flex-direction: column</h2>
    <div class="flexbox column">
      <div></div>
      <div></div>
      <div></div>
      <div></div>
      <div></div>
      <div></div>
      <div></div>
    </div>
  </section>
</article>
```

```html
<p>
  <label
    >Change the size of the inset.
    <input type="range" min="-40" max="16" value="12" id="inset"
  /></label>
  <output id="o">12px</output>
</p>
```

#### CSS

We use the `display` property to turn the `.flexbox` elements into flex containers. We balance the items into three flex lines using `flex-wrap` and `flex-line-count`. We define a `lightblue` `rule` to paint both row and column gaps, then overwrite the `column-rule-color`, setting darker `blue` column gap decorations. Finally, we set the `column-rule-inset` to a single value: `12px`.

```css
.flexbox {
  display: flex;
  flex-wrap: balance;
  flex-line-count: 3;
  gap: 20px;
  rule: 5px solid lightblue;
  column-rule-color: blue;

  column-rule-inset: 12px;
}
```

We also set the `flex-direction` on the `.column` container, to change the main axis of the flex container, and make the items flow in columns rather than rows.

```css
.column {
  flex-direction: column;
}
```

The rest of the CSS is hidden for brevity.

```css
body {
  font-family: sans-serif;
  text-align: center;
  line-height: 2rem;
}
h1 {
  font-size: 1.25em;
}
h2 {
  font-size: 1em;
}
article {
  display: flex;
  gap: 5vw;
  rule: 1px solid black;
  width: 100vw;
}
section {
  flex-basis: 45vw;
}
.flexbox > div {
  border: 1px solid green;
  background-color: lime;
  flex: 1 1 auto;
  height: 30px;
}
output {
  display: inline-block;
  width: 2em;
}
p {
  margin-top: 2.5em;
}
@layer no-support {
  @supports not (column-rule-inset: 12px) {
    body::before {
      content: "Your browser doesn't support the column-rule-inset property";
      background-color: wheat;
      display: block;
      text-align: center;
      padding: 1rem 0;
    }
  }
}
```

```js
const inset = document.getElementById("inset");
const containers = document.querySelectorAll(".flexbox");
const output = document.getElementById("o");

inset.addEventListener("input", () => {
  const val = `${inset.value}px`;
  containers[0].style.columnRuleInset = val;
  containers[1].style.columnRuleInset = val;
  output.innerText = val;
});
```

#### Result

Change the size of the inset. Note how all the column segments grow and shrink equally.

### Two-value syntax

This example demonstrates the effect of including or omitting a slash (`/`) with two length values.

#### HTML

```html
<code>column-rule-inset: 12px / 32px;</code>
```

We include a list with 16 items:

```html
<ul id="ul">
  <li>1</li>
  <li>2</li>
  <li>3</li>
  <li>4</li>
  <li>5</li>
  <li>6</li>
  <li>7</li>
  <li>8</li>
  <li>9</li>
  <li>10</li>
  <li>11</li>
  <li>12</li>
  <li>13</li>
  <li>15</li>
  <li>16</li>
</ul>
```

```html
<p>
  <label><input type="checkbox" id="slash" /> Remove the slash </label>
</p>

<p>
  <label
    >Change the size of the first value.
    <input type="range" min="-40" max="40" value="12" id="inset1"
  /></label>
  <output id="o1">12px</output>
</p>
<p>
  <label
    >Change the size of the second value.
    <input type="range" min="-40" max="40" value="32" id="inset2"
  /></label>
  <output id="o2">32px</output>
</p>
```

#### CSS

We create a 6-column grid container with a `20px` `gap` between adjacent items. We specify the `column-rule` and `row-rule` properties, adding column and row rules in those gaps. We set the column rules to be drawn on top of the row rules with the `rule-overlap` property, and set the `rule-break` property to break the rules at every `intersection`. We also add a `border` to delineate the container edges. Finally, we set the `column-rule-inset` property to `12px / 32px`, insetting all cap endpoints by `12px` and all junction endpoints by `32px`.

```css
ul {
  display: grid;
  grid-template-columns: repeat(6, auto);
  list-style-type: none;
  gap: 20px;
  column-rule: 10px solid olive;
  row-rule: 10px solid palegoldenrod;
  rule-overlap: column-over-row;
  rule-break: intersection;
  border: 1px solid;

  column-rule-inset: 12px / 32px;
}
```

The rest of the CSS is hidden for brevity.

```css
body {
  padding: 10px 20px;
}
ul {
  place-items: center;
  width: 95vw;
  padding: 0;
  line-height: 2rem;
}
li {
  text-align: center;
  font-family: sans-serif;
  background-color: #ededed;
  padding: 1em;
  width: 100%;
  box-sizing: border-box;
}
@layer no-support {
  @supports not (column-rule-inset: 12px / 32px) {
    body::before {
      content: "Your browser doesn't support the column-rule-inset property";
      background-color: wheat;
      display: block;
      text-align: center;
      padding: 1rem 0;
    }
  }
}
```

```js
const title = document.querySelector("code");
const slash = document.getElementById("slash");
const inset1 = document.getElementById("inset1");
const inset2 = document.getElementById("inset2");
const ul = document.getElementById("ul");
const output1 = document.getElementById("o1");
const output2 = document.getElementById("o2");

slash.addEventListener("input", () => {
  doEverything();
});

inset1.addEventListener("input", () => {
  doEverything();
});

inset2.addEventListener("input", () => {
  doEverything();
});

function doEverything() {
  const s = slash.checked ? " " : " / ";
  const one = (output1.innerText = `${inset1.value}px`);
  const two = (output2.innerText = `${inset2.value}px`);
  const txt = (ul.style.columnRuleInset = `${one} ${s} ${two}`);
  title.innerText = `column-rule-inset: ${txt};`;
}
```

Toggle the slash. When present, the first value specifies the cap endpoints (at the container's edge) while the second value specifies the junction endpoints. When removed, the first value specifies the starts, or tops, of the column rules and the second specifies the end, or bottom, insets. You can also use the sliders to change either or both values.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/column-rule-inset. Licence: CC BY-SA 2.5, code examples CC0.
