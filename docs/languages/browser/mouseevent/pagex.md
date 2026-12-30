# MouseEvent: pageX property

The **`pageX`** read-only property of the `MouseEvent` interface returns the X (horizontal) coordinate (in pixels) at which the mouse was clicked, relative to the left edge of the entire document.
This includes any portion of the document not currently visible.

Being based on the edge of the document as it is, this property takes into account any horizontal scrolling of the page.
For example, if the page is scrolled such that 200 pixels of the left side of the document are scrolled out of view, and the mouse is clicked 100 pixels inward from the left edge of the view, the value returned by `pageX` will be 300.

Originally, this property was defined as a `long` integer. The [CSSOM View Module](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/CSSOM_view) redefined it as a
`double` float. See the [Browser compatibility](#browser_compatibility) section for
details.

See [Coordinate systems](https://developer.mozilla.org/en-US/docs/Web/API/CSSOM_view_API/Coordinate_systems#page) for additional information about coordinates specified in this fashion.

## Value

A `double` floating-point number of pixels from the left edge of the _document_ at which the mouse was clicked, regardless of any scrolling or viewport positioning that may be in effect.

This property was originally specified in the Touch Events specification as a long integer, but was redefined in the CSSOM View Module to be a double-precision
floating-point number to allow for subpixel precision.
Even though numeric types both are represented by `Number` in JavaScript, they may be handled differently internally in the browser's code, resulting in potential behavior differences.

See [Browser compatibility](#browser_compatibility) to learn which browsers have been updated to use the revised data type.

## Examples

### Showing the mouse position relative to page origin

Let's take a look at an example that shows you the mouse's position relative to the page's origin.
Since this example is presented in an `<iframe>`, that top-left corner is the top-left corner of the frame, not the browser window.

#### HTML

```html
<div class="box">
  <p>Move the mouse around in this box to watch its coordinates change.</p>
  <p><code>pageX</code>: <span id="x">n/a</span></p>
  <p><code>pageY</code>: <span id="y">n/a</span></p>
</div>
```

The HTML is simple; the box we'll be watching for mouse events on is given the class `"box"`.
It has two `<span>` elements, one with the ID `"x"` and one with the ID `"y"`.
Those will be updated each time an event occurs to contain the latest mouse coordinates relative to the page.

#### CSS

The CSS used for this example is shown below.

```css
.box {
  width: 400px;
  height: 250px;
  border: 2px solid darkblue;
  background-color: blue;
  color: white;
  font:
    16px "Zilla",
    "Open Sans",
    "Helvetica",
    "Arial",
    sans-serif;
}
```

#### JavaScript

```js
const box = document.querySelector(".box");
const pageX = document.getElementById("x");
const pageY = document.getElementById("y");

function updateDisplay(event) {
  pageX.innerText = event.pageX;
  pageY.innerText = event.pageY;
}

box.addEventListener("mousemove", updateDisplay);
box.addEventListener("mouseenter", updateDisplay);
box.addEventListener("mouseleave", updateDisplay);
```

The JavaScript code uses `addEventListener()` to register the function `updateDisplay()` as the event handler for the `mousemove`, `mouseenter`, and `mouseleave` events.

`updateDisplay()` replaces the contents of the `<span>` elements meant to contain the X and Y coordinates with the values of `pageX`
and `pageY`.

#### Result

Try this out here:

### More examples

You can also see an example that demonstrates [how to access the mouse position](https://developer.mozilla.org/en-US/docs/Web/API/CSSOM_view_API/Coordinate_systems#example) information in every available coordinate system.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MouseEvent/pageX. Licence: CC BY-SA 2.5, code examples CC0.
