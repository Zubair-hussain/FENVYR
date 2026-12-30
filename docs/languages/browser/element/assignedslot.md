# Element: assignedSlot property

The **`assignedSlot`** read-only
property of the `Element` interface returns an
`HTMLSlotElement` representing the `<slot>` element the
node is inserted in.

## Value

An `HTMLSlotElement` instance, or `null` if the element is not
assigned to a slot, or if the associated shadow root was attached with its
`mode` set to `closed` (see
`Element.attachShadow` for further details).

## Examples

In our [simple-template example](https://github.com/mdn/web-components-examples/tree/main/simple-template) ([see it live](https://mdn.github.io/web-components-examples/simple-template/)), we create a trivial custom element example called
`<my-paragraph>` in which a shadow root is attached and then populated
using the contents of a template that contains a slot named `my-text`.

When `<my-paragraph>` is used in the document, the slot is populated
by a slottable element by including it inside the element with a
[`slot`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/slot) attribute
with the value `my-text`. Here is one such example:

```html
<my-paragraph>
  <span slot="my-text">Let's have some different text!</span>
</my-paragraph>
```

In our JavaScript file we get a reference to the `<span>` shown above,
then log a reference to the original `<slot>` element the
`<span>` was inserted in.

```js
let slottedSpan = document.querySelector("my-paragraph span");
console.log(slottedSpan.assignedSlot); // logs '<slot name="my-text">'
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/assignedSlot. Licence: CC BY-SA 2.5, code examples CC0.
