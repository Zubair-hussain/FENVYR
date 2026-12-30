# `<input type="checkbox">` HTML attribute value: Examples

The following example is an extended version of the "multiple checkboxes" example we saw above — it has more standard options, plus an "other" checkbox that when checked causes a text field to appear to enter a value for the "other" option. This is achieved with a short block of JavaScript. The example includes implicit labels, with the `<input>` directly inside the `<label>`. The text input, without a visible label, includes the [`aria-label`](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-label) attribute which provides its accessible name. This example also includes some CSS to improve the styling.

### HTML

```html
<fieldset>
  <legend>Choose your interests</legend>
  <div>
    <label>
      <input type="checkbox" id="coding" name="interest" value="coding" />
      Coding
    </label>
  </div>
  <div>
    <label>
      <input type="checkbox" id="music" name="interest" value="music" />
      Music
    </label>
  </div>
  <div>
    <label>
      <input type="checkbox" id="art" name="interest" value="art" />
      Art
    </label>
  </div>
  <div>
    <label>
      <input type="checkbox" id="sports" name="interest" value="sports" />
      Sports
    </label>
  </div>
  <div>
    <label>
      <input type="checkbox" id="cooking" name="interest" value="cooking" />
      Cooking
    </label>
  </div>
  <div>
    <label>
      <input type="checkbox" id="other" name="interest" value="other" />
      Other
    </label>
    <input
      type="text"
      id="otherValue"
      name="other"
      aria-label="Other interest" />
  </div>
</fieldset>
```

### CSS

```css
html {
  font-family: sans-serif;
}

div {
  margin-bottom: 10px;
}

fieldset {
  width: 600px;
  margin: 0 auto;
  background: cyan;
  border: 5px solid blue;
}

legend {
  padding: 10px;
  background: blue;
  color: cyan;
}
```

### JavaScript

```js
const otherCheckbox = document.querySelector("#other");
const otherText = document.querySelector("#otherValue");
otherText.style.visibility = "hidden";

otherCheckbox.addEventListener("change", () => {
  if (otherCheckbox.checked) {
    otherText.style.visibility = "visible";
    otherText.value = "";
  } else {
    otherText.style.visibility = "hidden";
  }
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/input/checkbox. Licence: CC BY-SA 2.5, code examples CC0.
