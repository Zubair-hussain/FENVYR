# Document: preferredStyleSheetSet property

> This is not standard.

The **`preferredStyleSheetSet`** read-only property of the `Document` interface returns the preferred style sheet set as set by the page author.

## Value

The author's preferred style sheet set. This is determined from the order of style sheet declarations and the
`Default-Style` HTTP header.

If there isn't a preferred style sheet set defined by the author, the empty string (`""`) is returned.

## Examples

```js
if (document.preferredStyleSheetSet) {
  console.log(
    `The preferred style sheet set is: ${document.preferredStyleSheetSet}`,
  );
} else {
  console.log("There is no preferred style sheet.");
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/preferredStyleSheetSet. Licence: CC BY-SA 2.5, code examples CC0.
