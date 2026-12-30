# HTMLElement: dir property

The **`HTMLElement.dir`** property indicates the text writing directionality of the content of the current element. It reflects the element's [`dir`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/dir) attribute.

Note that if the `dir` attribute is unspecified, the element itself may still inherit directionality from its parent. However, that inherited directionality is not reflected by this property's value.

The text writing directionality of an element is which direction that text goes (for support of different language systems). Arabic languages and Hebrew are typical languages using the RTL directionality.

## Value

One of the following:

- `"ltr"`
  - : Left-to-right writing direction.
- `"rtl"`
  - : Right-to-left writing direction.
- `"auto"`
  - : The direction of the element must be determined based on the contents of the element.
- `""`
  - : The default value; the directionality is inherited from the parent element.

## Examples

```js
const para = document.getElementById("para1");
para.dir = "rtl";
// change the text direction on a paragraph identified as "para1"
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLElement/dir. Licence: CC BY-SA 2.5, code examples CC0.
