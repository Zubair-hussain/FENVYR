# CSSValueList

> This is not standard.

The **`CSSValueList`** interface derives from the `CSSValue` interface and provides the abstraction of an ordered collection of CSS values.

> [!NOTE]
> This interface was part of an attempt to create a typed CSS Object Model. This attempt has been abandoned, and most browsers do
> not implement it.
>
> To achieve your purpose, you can use:
>
> - the untyped [CSS Object Model](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Object_Model), widely supported, or
> - the modern [CSS Typed Object Model API](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Typed_OM_API), less supported and considered experimental.

Some properties allow an empty list in their syntax. In that case, these properties take the `none` identifier. So, an empty list means that the property has the value `none`.

The items in the `CSSValueList` are accessible via an integral index, starting from 0.

## Instance properties

_Inherits properties from its parent, `CSSValue`_.

- `CSSValueList.length` (read-only) (deprecated) (not standard)
  - : An `unsigned long` representing the number of `CSSValues` in the list.

## Instance methods

- `CSSValueList.item()` (deprecated) (not standard)
  - : This method is used to retrieve a `CSSValue` by ordinal index. The order in this collection represents the order of the values in the CSS style property. If index is greater than or equal to the number of values in the list, this returns `null`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSValueList. Licence: CC BY-SA 2.5, code examples CC0.
