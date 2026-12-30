# Document: scrollingElement property

The **`scrollingElement`** read-only property of the
`Document` interface returns a reference to the `Element` that
scrolls the document. In standards mode, this is the root element of the
document, `document.documentElement`.

When in quirks mode, the `scrollingElement` attribute returns the HTML
`body` element if it exists and is _not_ [potentially scrollable](https://drafts.csswg.org/cssom-view/#potentially-scrollable), otherwise it returns `null`. This may look surprising but is true according to both the specification and browsers.

## Value

The `Element` that scrolls the document, usually the root element (unless not in standard mode).

## Examples

```js
const scrollElm = document.scrollingElement;
scrollElm.scrollTop = 0;
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/scrollingElement. Licence: CC BY-SA 2.5, code examples CC0.
