# `<input type="url">` HTML attribute value: Value

The `<input>` element's [`value`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#value) attribute contains a string that is automatically validated as conforming to URL syntax. More specifically, there are two possible value formats that will pass validation:

1. An empty string ("") indicates the user did not enter a value or that the value was removed.
2. A single properly-formed absolute URL. This doesn't necessarily mean the URL address exists, but it is at least formatted correctly. An entry matching `urlscheme://rest-of-url` can be valid, even if the `urlscheme` entered doesn't exist.

See [Validation](#validation) for details on how URLs are validated to ensure that they're formatted properly.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/input/url. Licence: CC BY-SA 2.5, code examples CC0.
