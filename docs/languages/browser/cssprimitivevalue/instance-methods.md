# CSSPrimitiveValue: Instance methods

- `CSSPrimitiveValue.getCounterValue()` (deprecated) (not standard)
  - : This method is used to get the [counter](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Counter_styles/Using_counters) value. If this CSS value doesn't contain a counter value, a `DOMException` is raised. Modification to the corresponding style property can be achieved using the `Counter` interface.
- `CSSPrimitiveValue.getFloatValue()` (deprecated) (not standard)
  - : This method is used to get a float value in a specified unit. If this CSS value doesn't contain a float value or can't be converted into the specified unit, a `DOMException` is raised.
- `CSSPrimitiveValue.getRGBColorValue()` (deprecated) (not standard)
  - : This method is used to get the RGB color. If this CSS value doesn't contain an RGB color value, a `DOMException` is raised. Modification to the corresponding style property can be achieved using the `RGBColor` interface.
- `CSSPrimitiveValue.getRectValue()` (deprecated) (not standard)
  - : This method is used to get the Rect value. If this CSS value doesn't contain a rect value, a `DOMException` is raised. Modification to the corresponding style property can be achieved using the `Rect` interface.
- `CSSPrimitiveValue.getStringValue()` (deprecated) (not standard)
  - : This method is used to get the string value. If the CSS value doesn't contain a string value, a `DOMException` is raised.
- `CSSPrimitiveValue.setFloatValue()` (deprecated) (not standard)
  - : A method to set the float value with a specified unit. If the property attached with this value cannot accept the specified unit or the float value, the value will be unchanged and a `DOMException` will be raised.
- `CSSPrimitiveValue.setStringValue()` (deprecated) (not standard)
  - : A method to set the string value with the specified unit. If the property attached to this value can't accept the specified unit or the string value, the value will be unchanged and a `DOMException` will be raised.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSPrimitiveValue. Licence: CC BY-SA 2.5, code examples CC0.
