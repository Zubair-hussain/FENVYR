# SVGStyleElement: Getting and setting properties

This example demonstrates how to get and set the properties of a style element, which in this case was specified in an SVG definition.

### HTML

The HTML contains an SVG definition for a [`<circle>`](https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Element/circle) with a [`<style>`](https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Element/style) element, along with an HTML [`<button>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button) element that will be used to enable and disable the style, and an HTML [`<textarea>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button) element for logging the property values.

```html
<button>Disable</button>
<textarea id="log" rows="6" cols="90"></textarea>
<svg
  xmlns="http://www.w3.org/2000/svg"
  xmlns:xlink="http://www.w3.org/1999/xlink">
  <style id="circle_style_id" media="(width >= 600px)">
    circle {
      fill: gold;
      stroke: green;
      stroke-width: 3px;
    }
  </style>
  <circle cx="60" cy="60" r="50" />
</svg>
```

Note that above we have set the `media` attribute on the `style` tag.
We have not set `type` as it is deprecated, or `disabled` because there is no such attribute (only the property on the element).

### JavaScript

The code below gets the `style` element (an `SVGStyleElement`) using its id.

```js
const svg = document.querySelector("svg");
const style = svg.getElementById("circle_style_id");
```

We then add a function to log the style properties.
This is called after initialization, whenever the frame resizes, and if the button is pressed.

```js
// Get logging text area
const log = document.getElementById("log");

function setLogText() {
  // Log current values of properties
  log.value = `style.media: ${style.media} (frame width: ${window.innerWidth})\n`; // 'all' by default
  log.value += `style.title: ${style.title}\n`; // no default value
  log.value += `style.disabled: ${style.disabled}\n`; // 'false' by default
  log.value += `style.type: ${style.type}\n`; // deprecated (do not use)
  log.value += `style.sheet.rules[0].cssText: ${style.sheet.rules[0].cssText}\n`;
}

// Log initial property values
setLogText();

// Log when the frame resizes
addEventListener("resize", () => {
  setLogText();
});
```

Last of all we set an event handler for the button.
When the button is clicked the `disabled` property is toggled.
This also updates the log and the button text.

```js
const button = document.querySelector("button");

button.addEventListener("click", () => {
  style.disabled = !style.disabled;
  button.textContent = style.disabled ? "Enable" : "Disable";

  // Log after button presses
  setLogText();
});
```

### Result

The result is shown below.
Toggle the button to enable and disable the SVG style element.
If the SVG style is not disabled, you can also resize the window width to see the effect of the `media` property on the style when the frame holding the live example is 600px wide.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SVGStyleElement. Licence: CC BY-SA 2.5, code examples CC0.
