# Sanitizer: Examples

For more examples see the [HTML Sanitizer API](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API) and the individual methods.
Below we show a few examples of how you might create different sanitizer configurations.

### Creating a default sanitizer

The default sanitizer is constructed as shown below.

```js
const sanitizer = new Sanitizer();
```

The XSS-safe [sanitization methods](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#sanitization_methods) create the same sanitizer automatically if no options are passed.

### Creating an empty sanitizer

To create an empty sanitizer, pass an empty object to the constructor.
The resulting sanitizer configuration is a [remove configuration](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#remove_configurations) with empty arrays.

```js
const sanitizer = new Sanitizer({});
console.log(sanitizer.get());
/*
{
  "comments": true,
  "removeAttributes": [],
  "removeElements": []
}
*/
```

### Creating an "allow" sanitizer

This example shows how you might create an "allow sanitizer": a sanitizer that allows only a subset of attributes and elements.

The code first uses the `Sanitizer()` constructor to create a `Sanitizer`, specifying a `SanitizerConfig` that allows the element `<div>`, `<p>` and `<script>`.

The example then uses `allowElement()` to further allow `<span>` elements, `allowAttribute()` to allow the `id` attribute on any element, and `replaceElementWithChildren()` method to set that any `<b>` elements should be replaced by their inner content (this is a kind of "allow" in that you are explicitly specifying some entities to keep).
Lastly we specify that comments should be retained.

```js
const sanitizer = new Sanitizer({ elements: ["div", "p", "script"] });
sanitizer.allowElement("span");
sanitizer.allowAttribute("id");
sanitizer.replaceElementWithChildren("b");
sanitizer.setComments(true);
sanitizer.allowProcessingInstruction("marker");
```

### Creating a "remove" sanitizer

This example shows how you might create a "remove sanitizer", specifying items to remove from the input.

The code first uses the `Sanitizer()` constructor to create a `Sanitizer`, specifying a `SanitizerConfig` that removes the element `<span>` and `<script>`.
We then use `removeElement()` to add `<h6>` to the array of elements to be removed, and `removeAttribute()` to remove `lang` from the attributes list. We also remove comments.

```js
const sanitizer = new Sanitizer({ removeElements: ["span", "script"] });
sanitizer.removeElement("h6");
sanitizer.removeAttribute("lang");
sanitizer.setComments(false);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Sanitizer. Licence: CC BY-SA 2.5, code examples CC0.
