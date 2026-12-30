# Element: setAttribute() method: Examples

### Setting safe attributes

This example uses `setAttribute()` to set the `name` and `disabled` attributes on a `<button>`.
These attributes are both XSS-safe.
Since their values are not executed or parsed as HTML into the DOM, we don't need to pass trusted types.

#### HTML

```html
<div>
  <button id="reset" type="button">Reset</button>
  <button id="toggle_disabled">Toggle</button>
</div>
<button id="hello_button">Some Text</button>
```

```css
button {
  height: 30px;
  width: 100px;
  margin: 1em;
}
```

#### JavaScript

First we get the button element and set its `name` attribute to "helloButton" using `setAttribute()`.
To demonstrate that the attribute name did change, we then get the attribute text and display it on the button.

```js
const helloButton = document.querySelector("#hello_button");
helloButton.setAttribute("name", "helloButton");

// Set button text to name to show the attribute changed
helloButton.innerText = helloButton.getAttribute("name");
```

This code is for the reset button.
It simply reloads the frame.

```js
const reloadButton = document.querySelector("#reset");
reloadButton.addEventListener("click", () => document.location.reload());
```

Next we show how to set and reset a boolean attribute.
When the toggle button is clicked we check if the boolean `disabled` property is defined (this property reflects the `disabled` attribute, and is `true` if the button is disabled and `false` otherwise).
If the button is disabled we call `Element.removeAttribute()` to remove the attribute, which in turn enables the button.
If the button is enabled, we disable the button by setting the `disabled` attribute to `"disabled"`.

```js
const toggleDisabledButton = document.querySelector("#toggle_disabled");

toggleDisabledButton.addEventListener("click", () => {
  if (helloButton.disabled) {
    // Button is disabled. Enable by removing attribute
    helloButton.removeAttribute("disabled");
  } else {
    // Button enabled. Disable by setting value to anything
    // (normally "" or "disabled")
    helloButton.setAttribute("disabled", "disabled");
  }
});
```

#### Results

The running example is shown below.
You can see that the bottom button text is "helloButton", as we've set the name property and then it used it to set the button text.
You can press the "Toggle" button to disable and enable the "helloButton".

### Setting unsafe attributes

In this example we'll show how you might mitigate the risks of calling `setAttribute()` to set the `srcdoc` attribute on an `<iframe>`.
This attribute sets the source HTML of a frame, and can hence inject potentially untrusted or unsafe code into the DOM.

The approach would be similar for setting `src` on HTML script elements, `href` on SVG script elements, and the `onXxxx` event handler attributes: the main difference is that you pass them different trusted type objects.

Trusted types are not yet supported on all browsers, so first we define the [trusted types tinyfill](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#trusted_types_tinyfill).
This acts as a transparent replacement for the Trusted Types JavaScript API:

```js
if (typeof trustedTypes === "undefined")
  trustedTypes = { createPolicy: (n, rules) => rules };
```

Next we create a `TrustedTypePolicy` that defines a `createHTML()` for transforming an input string into `TrustedHTML` instances.
Commonly, implementations of `createHTML()` use a library such as [DOMPurify](https://github.com/cure53/DOMPurify) to sanitize the input, as shown below:

```js
const policy = trustedTypes.createPolicy("my-policy", {
  createHTML: (input) => DOMPurify.sanitize(input),
});
```

Then we use this `policy` object to create a `TrustedHTML` object from the potentially unsafe input string, and assign the result to the element:

```js
// The potentially malicious string
const untrustedString = "<p>I might be XSS</p><img src='x' onerror='alert(1)'>";

// Create a TrustedHTML instance using the policy
const trustedHTML = policy.createHTML(untrustedString);

// Inject the TrustedHTML (which contains a trusted string)
const iframeElement = document.querySelector("#an_iframe");
iframeElement.setAttribute("srcdoc", trustedHTML);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/setAttribute. Licence: CC BY-SA 2.5, code examples CC0.
