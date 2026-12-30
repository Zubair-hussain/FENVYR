# SanitizerConfig: Examples

### Creating an "allow" configuration

This example shows how you might create an "allow" sanitizer configuration that allows specific elements and attributes, replaces `<b>` elements with their children, allows comments to be included in the output, and requires that `data-*` attributes are explicitly listed in the `attributes` array to be included.
The configuration object is passed to the `Sanitizer()` constructor.

```js
const sanitizer = new Sanitizer({
  elements: ["div", "p", "script"],
  attributes: ["id"],
  replaceWithChildrenElements: ["b"],
  processingInstructions: ["start", "end", "marker"],
  comments: true,
  dataAttributes: false,
});
```

### Creating a "remove" configuration

This example shows how you might create a "remove" sanitizer configuration that removes both elements and attributes.

```js
const sanitizer = new Sanitizer({
  removeElements: ["span", "script"],
  removeAttributes: ["lang", "id"],
  comments: false,
});
```

### Allow element and remove attribute configuration

This example shows how you might create a "hybrid" sanitizer configuration that allows some elements and removes certain attributes.
You might similarly specify a configuration that removes elements and allows attributes.

```js
const sanitizer = new Sanitizer({
  elements: ["span", "script"],
  removeAttributes: ["lang", "id"],
});
```

Note that you having both allow and remove arrays for elements, or both allow and remove arrays for attributes is not a [valid configuration](#valid_configuration), and would result in a `TypeError`.

### Invalid configurations

This sections shows a number of invalid configurations.
These will throw a `TypeError`.

Invalid because both `elements` and `removeElements` are defined:

```js
const sanitizer1 = new Sanitizer({
  elements: ["span", "script"],
  removeElements: ["div", "b"],
});
```

Invalid because `<span>` is in both `elements` and `replaceWithChildrenElements`:

```js
const sanitizer2 = new Sanitizer({
  elements: ["span", "div"],
  replaceWithChildrenElements: ["span"],
});
```

Invalid because the redundant attribute `"data-test"` is defined when `dataAttributes` is true:

```js
const sanitizer3 = new Sanitizer({
  attributes: ["lang", "id", "data-test"],
  dataAttributes: true,
});
```

Invalid because it has `removeAttributes` and `dataAttributes` defined:

```js
const sanitizer4 = new Sanitizer({
  removeAttributes: ["lang", "id"],
  dataAttributes: true,
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SanitizerConfig. Licence: CC BY-SA 2.5, code examples CC0.
