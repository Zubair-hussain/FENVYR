# HTMLInputElement: stepDown() method: Exceptions

- `InvalidStateError` `DOMException`
  - : Thrown in one of the following cases:
    - if the method is not applicable to for the current
      [`type`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#type) value,
    - if the element has no [`step`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#step) value,
    - if the [`value`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#value) cannot be converted to a number,
    - if the resulting value is above the [`max`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#max) or below the
      [`min`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#min).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/stepDown. Licence: CC BY-SA 2.5, code examples CC0.
