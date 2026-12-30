# HTMLFormElement: Instance properties

_This interface also inherits properties from its parent, `HTMLElement`._

- `HTMLFormElement.acceptCharset`
  - : A string reflecting the value of the form's [`accept-charset`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/form#accept-charset) HTML attribute.
- `HTMLFormElement.action`
  - : A string reflecting the value of the form's [`action`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/form#action) HTML attribute, containing the URI of a program that processes the information submitted by the form.
- `HTMLFormElement.autocomplete`
  - : A string reflecting the value of the form's [`autocomplete`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/autocomplete) HTML attribute, indicating whether the controls in this form can have their values automatically populated by the browser.
- `HTMLFormElement.encoding` or `HTMLFormElement.enctype`
  - : A string reflecting the value of the form's [`enctype`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/form#enctype) HTML attribute, indicating the type of content that is used to transmit the form to the server. Only specified values can be set. The two properties are synonyms.
- `HTMLFormElement.elements` (read-only)
  - : A `HTMLFormControlsCollection` holding all form controls belonging to this form element.
- `HTMLFormElement.length` (read-only)
  - : A `long` reflecting the number of controls in the form.
- `HTMLFormElement.name`
  - : A string reflecting the value of the form's [`name`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/form#name) HTML attribute, containing the name of the form.
- `HTMLFormElement.noValidate`
  - : A boolean value reflecting the value of the form's [`novalidate`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/form#novalidate) HTML attribute, indicating whether the form should not be validated.
- `HTMLFormElement.method`
  - : A string reflecting the value of the form's [`method`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/form#method) HTML attribute, indicating the HTTP method used to submit the form. Only specified values can be set.
- `HTMLFormElement.rel`
  - : A string reflecting the value of the form's [`rel`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel) HTML attribute, which represents what kinds of links the form creates as a space-separated list of enumerated values.
- `HTMLFormElement.relList` (read-only)
  - : A `DOMTokenList` that reflects the [`rel`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel) HTML attribute, as a list of tokens.
- `HTMLFormElement.target`
  - : A string reflecting the value of the form's [`target`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/form#target) HTML attribute, indicating where to display the results received from submitting the form.

Named inputs are added to their owner form instance as properties, and can overwrite native properties if they share the same name (e.g., a form with an input named `action` will have its `action` property return that input instead of the form's [`action`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/form#action) HTML attribute).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLFormElement. Licence: CC BY-SA 2.5, code examples CC0.
