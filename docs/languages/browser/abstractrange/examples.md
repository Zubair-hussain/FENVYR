# AbstractRange: Examples

### Cloning a word from a paragraph

Consider this simple HTML fragment.

```html
<p><strong>This</strong> is a paragraph.</p>
```

Imagine using a `Range` to extract the word "paragraph" from this. The code to do that looks like the following:

```js
const paraNode = document.querySelector("p");
const paraTextNode = paraNode.childNodes[1];

const range = document.createRange();
range.setStart(paraTextNode, 6);
range.setEnd(paraTextNode, paraTextNode.length - 1);

const fragment = range.cloneContents();
document.body.appendChild(fragment);
```

First we get references to the paragraph node itself as well as to the _second_ child node within the paragraph. The first child is the `<strong>` element. The second child is the text node " is a paragraph.".

With the text node reference in hand, we create a new `Range` object by calling `createRange()` on the `Document` itself. We set the starting position of the range to the sixth character of the text node's string, and the end position to the length of the text node's string minus one. This sets the range to encompass the word "paragraph".

We then finish up by calling `cloneContents()` on the `Range` to create a new `DocumentFragment` object which contains the portion of the document encompassed by the range. After that, we use `appendChild()` to add that fragment at the end of the document's body, as obtained from `document.body`.

The result looks like this:

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/AbstractRange. Licence: CC BY-SA 2.5, code examples CC0.
