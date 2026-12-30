# CSSValue

> This is not standard.

The **`CSSValue`** interface represents the current computed value of a CSS property.

> [!NOTE]
> This interface was part of an attempt to create a typed CSS Object Model. This attempt has been abandoned, and most browsers do
> not implement it.
>
> To achieve your purpose, you can use:
>
> - the untyped [CSS Object Model](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Object_Model), widely supported, or
> - the modern [CSS Typed Object Model API](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Typed_OM_API), less supported and considered experimental.

## Instance properties

- `CSSValue.cssText` (deprecated) (not standard)
  - : A string representing the current value.
- `CSSValue.cssValueType` (read-only) (deprecated) (not standard)
  - : An `unsigned short` representing a code defining the type of the value. Possible values are:

    | Constant              | Description                                                                                                                                                                                              |
    | --------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
    | `CSS_CUSTOM`          | The value is a custom value.                                                                                                                                                                             |
    | `CSS_INHERIT`         | The value is inherited and the `cssText` contains `"inherit"`.                                                                                                                                           |
    | `CSS_PRIMITIVE_VALUE` | The value is a primitive value and an instance of the `CSSPrimitiveValue` interface can be obtained by using binding-specific casting methods on this instance of the `CSSValue` interface. |
    | `CSS_VALUE_LIST`      | The value is a `CSSValue` list and an instance of the `CSSValueList` interface can be obtained by using binding-specific casting methods on this instance of the `CSSValue` interface.      |

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSValue. Licence: CC BY-SA 2.5, code examples CC0.
