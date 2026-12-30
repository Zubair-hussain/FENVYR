# MouseEvent: relatedTarget property

The **`MouseEvent.relatedTarget`** read-only property is the secondary target for the mouse event, if there is one.

That is:

<table class="no-markdown">
  <thead>
    <tr>
      <th>Event name</th>
      <th><code>target</code></th>
      <th><code>relatedTarget</code></th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td>`mouseenter`</td>
      <td>
        The `EventTarget` the pointing device entered to
      </td>
      <td>
        The `EventTarget` the pointing device exited from
      </td>
    </tr>
    <tr>
      <td>`mouseleave`</td>
      <td>
        The `EventTarget` the pointing device exited from
      </td>
      <td>
        The `EventTarget` the pointing device entered to
      </td>
    </tr>
    <tr>
      <td>`mouseout`</td>
      <td>
        The `EventTarget` the pointing device exited from
      </td>
      <td>
        The `EventTarget` the pointing device entered to
      </td>
    </tr>
    <tr>
      <td>`mouseover`</td>
      <td>
        The `EventTarget` the pointing device entered to
      </td>
      <td>
        The `EventTarget` the pointing device exited from
      </td>
    </tr>
    <tr>
      <td>`dragenter`</td>
      <td>
        The `EventTarget` the pointing device entered to
      </td>
      <td>
        The `EventTarget` the pointing device exited from
      </td>
    </tr>
    <tr>
      <td>`dragleave`</td>
      <td>
        The `EventTarget` the pointing device exited from
      </td>
      <td>
        The `EventTarget` the pointing device entered to
      </td>
    </tr>
  </tbody>
</table>

For events with no secondary target, `relatedTarget` returns
`null`.

`FocusEvent.relatedTarget` is a similar property for focus events.

## Value

An `EventTarget` object or `null`.

## Examples

Try moving your mouse cursor into and out of the red and blue boxes.

### HTML

```html
<body id="body">
  <div id="outer">
    <div id="red"></div>
    <div id="blue"></div>
  </div>
  <p id="log"></p>
</body>
```

### CSS

```css
#outer {
  width: 250px;
  height: 125px;
  display: flex;
}

#red {
  flex-grow: 1;
  background: red;
}

#blue {
  flex-grow: 1;
  background: blue;
}

#log {
  max-height: 120px;
  overflow-y: scroll;
}
```

### JavaScript

```js
const mouseoutLog = document.getElementById("log"),
  red = document.getElementById("red"),
  blue = document.getElementById("blue");

red.addEventListener("mouseover", overListener);
red.addEventListener("mouseout", outListener);
blue.addEventListener("mouseover", overListener);
blue.addEventListener("mouseout", outListener);

function outListener(event) {
  let related = event.relatedTarget ? event.relatedTarget.id : "unknown";

  mouseoutLog.innerText = `\nfrom ${event.target.id} into ${related} ${mouseoutLog.innerText}`;
}

function overListener(event) {
  let related = event.relatedTarget ? event.relatedTarget.id : "unknown";

  mouseoutLog.innerText = `\ninto ${event.target.id} from ${related} ${mouseoutLog.innerText}`;
}
```

### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MouseEvent/relatedTarget. Licence: CC BY-SA 2.5, code examples CC0.
