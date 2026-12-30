# SVGStyleElement: Examples

### Dynamically adding an SVG style element

To dynamically create an SVG style element (`SVGStyleElement`), you need to use [`Document.createElementNS()`](https://developer.mozilla.org/en-US/docs/Web/API/Document/createElementNS), specifying a `style` element in the SVG namespace.

> [!NOTE]
> [`Document.createElement()`](https://developer.mozilla.org/en-US/docs/Web/API/Document/createElement) can't be used to create SVG style elements (it returns an [`HTMLStyleElement`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLStyleElement)).

Given the following SVG element:

```html
<svg
  xmlns="http://www.w3.org/2000/svg"
  xmlns:xlink="http://www.w3.org/1999/xlink">
  <circle cx="50" cy="50" r="25" />
</svg>
```

You can create an SVG style element as shown:

```js
// Get the SVG element object by tag name
const svg = document.querySelector("svg");

// Create the `style` element in the SVG namespace
const style = document.createElementNS("http://www.w3.org/2000/svg", "style");
const node = document.createTextNode("circle { fill: red; }");
style.appendChild(node);

// Append the style element to the SVG element
svg.appendChild(style);
```

### Accessing an existing SVG style

You can access an SVG style element that was defined in HTML (or an SVG file) using the normal HTML methods for getting tags, ids, and so on.
These include: `Document.getElementsByTagName()`, `Document.getElementById()`, `Document.querySelector()`, `Document.querySelectorAll()`, and so on.

For example, consider the HTML below that defines an SVG file with a style element.

```html
<svg
  xmlns="http://www.w3.org/2000/svg"
  xmlns:xlink="http://www.w3.org/1999/xlink">
  <style id="circle_style_id">
    circle {
      fill: gold;
      stroke: green;
      stroke-width: 3px;
    }
  </style>
  <circle cx="50" cy="50" r="25" />
</svg>
```

To fetch the first `style` element in the first `svg` element, you might use `Document.querySelector()` as shown below.

```js
const svg = document.querySelector("svg");
const style = svg.querySelector("style");
```

Alternatively, you can could use `Document.getElementById()`, specifying the tag id:

```js
const svg = document.querySelector("svg");
const style = svg.getElementById("circle_style_id");
```

Or just get the element from document by id (in this case using `document.querySelector()`):

```js
const style = document.querySelector("#circle_style_id");
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SVGStyleElement. Licence: CC BY-SA 2.5, code examples CC0.
