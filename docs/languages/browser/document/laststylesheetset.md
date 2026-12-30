# Document: lastStyleSheetSet property

> This is not standard.

The **`lastStyleSheetSet`** read-only property of the `Document` interface returns the last enabled style sheet set. This property's value changes whenever the `document.selectedStyleSheetSet` property is changed.

## Value

The style sheet set that was most recently set. If the current style sheet set has not been changed by setting `document.selectedStyleSheetSet`, the returned value is `null`.

> [!NOTE]
> This value doesn't change when
> `document.enableStyleSheetsForSet()` is called.

## Examples

```js
let lastSheetSet = document.lastStyleSheetSet;

if (!lastSheetSet) {
  lastSheetSet = "Style sheet not yet changed";
} else {
  console.log(`The last style sheet set is: ${lastSheetSet}`);
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/lastStyleSheetSet. Licence: CC BY-SA 2.5, code examples CC0.
