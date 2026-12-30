# Document: selectedStyleSheetSet property

> This is not standard.

The **`selectedStyleSheetSet`** property indicates the name of the style sheet set that's currently in use.

## Value

The name of the style sheet set currently in use. You can also set the current style sheet set using this property.

Setting the value of this property is equivalent to calling
`document.enableStyleSheetsForSet()` with the value of
`currentStyleSheetSet`, then setting the value of
`lastStyleSheetSet` to that value as well.

> [!NOTE]
> This attribute's value is live; directly changing
> the `disabled` attribute on style sheets will affect the value of this
> attribute.

## Examples

```js
console.log(`Current style sheet set: ${document.selectedStyleSheetSet}`);

document.selectedStyleSheetSet = "Some other style sheet";
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/selectedStyleSheetSet. Licence: CC BY-SA 2.5, code examples CC0.
