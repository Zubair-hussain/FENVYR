# HTMLElement: drag event

The `drag` event of the `HTMLElement` interface is fired repeatedly while the user drags an element or a text selection. It is fired at the element being dragged, or for a text selection, at the text node where the drag started.

This event is cancelable and may bubble up to the `Document` and `Window` objects.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("drag", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
ondrag = (event) => { }
```

## Event type

A `DragEvent`. Inherits from `MouseEvent`, `UIEvent`, and `Event`.

## Description

A `drag` event reports where the pointer is during the drag, in the coordinate properties that `DragEvent` inherits from `MouseEvent`, such as `clientX`, `clientY`, `pageX`, and `screenX`.

How often the `drag` event fires depends on the browser, operating system, and pointer movement. The event can continue to fire while the pointer is stationary and can fire more frequently while it is moving. Do not rely on a fixed interval or expect an event for every pointer movement. The [HTML specification](https://html.spec.whatwg.org/multipage/dnd.html#drag-and-drop-processing-model) says the event fires every 350 ms (±200 ms), but in practice browsers fire it based on the operating system's own drag-and-drop updates and timers, so this interval does not describe all browser behavior.

## Examples

### Dragging an element into a drop zone

This example shows how to drag an element into a drop zone. While you drag, the dragged element is made half transparent, and the drop zone is highlighted when the element is over it. When you drop the element, it's moved into the drop zone. The `drag` event handler also logs the pointer coordinates from the latest `drag` event.

#### HTML

```html
<div class="dropzone">
  <div id="draggable" draggable="true">This div is draggable</div>
</div>
<div class="dropzone" id="drop-target"></div>
<button id="reset" type="button">Reset</button>
<pre id="log"></pre>
```

#### CSS

```css
body {
  /* Prevent the user from selecting text in the example */
  user-select: none;
}

#draggable {
  text-align: center;
  background: white;
}

.dropzone {
  width: 200px;
  height: 20px;
  background: blueviolet;
  margin: 10px;
  padding: 10px;
}

.dropzone.dragover {
  background-color: purple;
}

.dragging {
  opacity: 0.5;
}
```

#### JavaScript

```js
let dragged;

const logElement = document.getElementById("log");
function log(text) {
  logElement.innerText = text;
}

// Events fired on the dragged element
const source = document.getElementById("draggable");
source.addEventListener("drag", (event) => {
  // Show the pointer coordinates of the latest drag event
  log(
    [
      `clientX: ${event.clientX}, clientY: ${event.clientY}`,
      `pageX: ${event.pageX}, pageY: ${event.pageY}`,
      `screenX: ${event.screenX}, screenY: ${event.screenY}`,
    ].join("\n"),
  );
});

source.addEventListener("dragstart", (event) => {
  // Store a reference to the dragged element
  dragged = event.target;
  // Make it half transparent
  event.target.classList.add("dragging");
});

source.addEventListener("dragend", (event) => {
  // Reset the transparency
  event.target.classList.remove("dragging");
  // Clear the reference, so a later drop from outside the page is ignored
  dragged = null;
});

// Events fired on the drop target
const target = document.getElementById("drop-target");
target.addEventListener("dragover", (event) => {
  // Prevent default to allow drop
  event.preventDefault();
});

target.addEventListener("dragenter", (event) => {
  // Highlight potential drop target when the draggable element enters it
  if (event.target.classList.contains("dropzone")) {
    event.target.classList.add("dragover");
  }
});

target.addEventListener("dragleave", (event) => {
  // Reset background of potential drop target when the draggable element leaves it
  if (event.target.classList.contains("dropzone")) {
    event.target.classList.remove("dragover");
  }
});

target.addEventListener("drop", (event) => {
  // Prevent default action (open as link for some elements)
  event.preventDefault();
  // Move the dragged element to the drop target, if it was dragged from this page
  if (dragged && event.target.classList.contains("dropzone")) {
    event.target.classList.remove("dragover");
    event.target.appendChild(dragged);
  }
});

const reset = document.getElementById("reset");
reset.addEventListener("click", () => {
  window.location.reload();
});
```

#### Result

Drag the element into the second drop zone. While you drag, the log shows the pointer coordinates from the latest `drag` event. Reset the example by pressing the "Reset" button.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLElement/drag_event. Licence: CC BY-SA 2.5, code examples CC0.
