# ProcessingInstruction: Examples

### Basic usage

This example shows a processing instruction with a `target` of `display` and `data` of `table-view`.

```xml
<?display table-view?>
```

### Reserved XML target example

```xml
<?xml-stylesheet href="styles.css"?>
```

This example shows a processing instruction with a target of `xml-stylesheet` and `data` of `href="styles.css"`.

### Usage with `<template for>` patching

This example uses the `<?start>` and `<?end>` processing instructions as placeholders and later on fills in the contents using `<template for>`. Both exclude the optional trailing `?`.

```html
<body>
  <div>
    <?start name="placeholder">
    Loading...
    <?end>
  </div>
  ...
  <template for="placeholder">
    Lorem Ipsum...
  </template>
  ...
</body>
```

This example also demonstrates the lack of processing instruction children and nesting. The `<?start>` and `<?end>` processing instructions, although linked in terms of `<template for>`, are not linked in terms of the DOM and do not cause the `Loading...` content in between to be a child (as demonstrated by the lack of indentation).

### Using methods as opposed to the `data` attribute

This example creates a processing instruction using the `createProcessingInstruction()` method. It then logs the processing instruction's data (accessed via its `CharacterData.data` property) and then its two attributes individually (accessed via its `ProcessingInstruction.getAttribute()` method).

```js
const pi = document.createProcessingInstruction(
  "my-target",
  "my-data1='value1' my-data2='value2'",
);

console.log(pi.data);
console.log(pi.getAttribute("my-data1"));
console.log(pi.getAttribute("my-data2"));
// logs
// my-data1='value1' my-data2='value2'
// value1
// value2
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/ProcessingInstruction. Licence: CC BY-SA 2.5, code examples CC0.
