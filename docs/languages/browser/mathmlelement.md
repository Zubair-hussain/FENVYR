# MathMLElement

The **`MathMLElement`** interface represents any [MathML](https://developer.mozilla.org/en-US/docs/Web/MathML) element.

## Instance properties

_Also inherits properties from its parent, `Element`_.

- `MathMLElement.attributeStyleMap` (read-only)
  - : A `StylePropertyMap` representing the declarations of the element's `style` attribute.
- `MathMLElement.autofocus`
  - : Whether the control should be focused when the page loads, or when a `<dialog>` or [popover](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/popover) become shown.
- `MathMLElement.dataset` (read-only)
  - : A `DOMStringMap` object which provides a list of key/value pairs of named data attributes which correspond to [custom data attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/How_to/Use_data_attributes) attached to the element. These correspond to MathML's [`data-*`](https://developer.mozilla.org/en-US/docs/Web/MathML/Reference/Global_attributes/data-*) global attributes.
- `MathMLElement.nonce`
  - : Returns the cryptographic number used once that is used by Content Security Policy to determine whether a given fetch will be allowed to proceed.
- `MathMLElement.style`
  - : A `CSSStyleDeclaration` representing the declarations of the element's `style` attribute.
- `MathMLElement.tabIndex`
  - : The position of the element in the tabbing order.

## Instance methods

_This interface also inherits methods from its parent, `Element`_.

- `MathMLElement.blur()`
  - : Removes keyboard focus from the currently focused element.
- `MathMLElement.focus()`
  - : Makes the element the current keyboard focus.

## Examples

### MathML

```html
<math>
  <msqrt>
    <mi>x</mi>
  </msqrt>
</math>
```

### JavaScript

```js
document.querySelector("msqrt").constructor.name; // MathMLElement
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MathMLElement. Licence: CC BY-SA 2.5, code examples CC0.
