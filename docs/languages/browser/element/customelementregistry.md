# Element: customElementRegistry property

The **`customElementRegistry`** read-only property of the `Element` interface returns the `CustomElementRegistry` object associated with this element, or `null` if one has not been set.

An element's `customElementRegistry` is set when the element is created (for example, via `Document.createElement()` with the `customElementRegistry` option, or when parsed in a context that has a scoped registry). Once set to a `CustomElementRegistry` object, it cannot be changed. The registry determines which [custom element](https://developer.mozilla.org/en-US/docs/Web/API/Web_components/Using_custom_elements) definitions are used when the element is [upgraded](https://developer.mozilla.org/en-US/docs/Web/API/CustomElementRegistry/upgrade).

## Value

A `CustomElementRegistry` object, or `null`.

## Examples

### Accessing an element's custom element registry

This example creates a scoped registry, attaches it to a shadow root, and then reads back the `customElementRegistry` property from an element inside the shadow tree to confirm it matches the scoped registry.

```js
const myRegistry = new CustomElementRegistry();
myRegistry.define(
  "my-element",
  class extends HTMLElement {
    connectedCallback() {
      this.textContent = "Hello from scoped registry!";
    }
  },
);

const host = document.createElement("div");
document.body.appendChild(host);
const shadow = host.attachShadow({
  mode: "open",
  customElementRegistry: myRegistry,
});
shadow.innerHTML = "<my-element></my-element>";

const el = shadow.querySelector("my-element");
console.log(el.customElementRegistry === myRegistry); // true
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/customElementRegistry. Licence: CC BY-SA 2.5, code examples CC0.
