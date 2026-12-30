# CSSPrimitiveValue: Instance properties

_Inherits properties from its parent, `CSSValue`_.

- `CSSPrimitiveValue.primitiveType` (read-only) (deprecated) (not standard)
  - : An `unsigned short` representing the type of the value. Possible values are:

    | Constant         | Description                                                                                                                                                                 |
    | ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
    | `CSS_ATTR`       | The value is an `attr()` function. The value can be obtained by using the `getStringValue()` method.                                                   |
    | `CSS_CM`         | The value is a `&lt;length&gt;` in centimeters. The value can be obtained by using the `getFloatValue()` method.                                               |
    | `CSS_COUNTER`    | The value is a [counter or counters](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Counter_styles/Using_counters) function. The value can be obtained by using the `getCounterValue()` method. |
    | `CSS_DEG`        | The value is an `&lt;angle&gt;` in degrees. The value can be obtained by using the `getFloatValue()` method.                                                   |
    | `CSS_DIMENSION`  | The value is a `&lt;number&gt;` with an unknown dimension. The value can be obtained by using the `getFloatValue()` method.                                    |
    | `CSS_EMS`        | The value is a `&lt;length&gt;` in em units. The value can be obtained by using the `getFloatValue()` method.                                                  |
    | `CSS_EXS`        | The value is a `&lt;length&gt;` in ex units. The value can be obtained by using the `getFloatValue()` method.                                                  |
    | `CSS_GRAD`       | The value is an `&lt;angle&gt;` in grads. The value can be obtained by using the `getFloatValue()` method.                                                     |
    | `CSS_HZ`         | The value is a `&lt;frequency&gt;` in Hertz. The value can be obtained by using the getFloatValue method.                                                      |
    | `CSS_IDENT`      | The value is an identifier. The value can be obtained by using the `getStringValue()` method.                                                                               |
    | `CSS_IN`         | The value is a `&lt;length&gt;` in inches. The value can be obtained by using the `getFloatValue()` method.                                                    |
    | `CSS_KHZ`        | The value is a `&lt;frequency&gt;` in Kilohertz. The value can be obtained by using the `getFloatValue()` method.                                              |
    | `CSS_MM`         | The value is a `&lt;length&gt;` in millimeters. The value can be obtained by using the `getFloatValue()` method.                                               |
    | `CSS_MS`         | The value is a `&lt;time&gt;` in milliseconds. The value can be obtained by using the `getFloatValue()` method.                                                |
    | `CSS_NUMBER`     | The value is a simple `&lt;number&gt;`. The value can be obtained by using the `getFloatValue()` method.                                                       |
    | `CSS_PC`         | The value is a `&lt;length&gt;` in picas. The value can be obtained by using the `getFloatValue()` method.                                                     |
    | `CSS_PERCENTAGE` | The value is a `&lt;percentage&gt;`. The value can be obtained by using the `getFloatValue()` method.                                                          |
    | `CSS_PT`         | The value is a `&lt;length&gt;` in points. The value can be obtained by using the `getFloatValue()` method.                                                    |
    | `CSS_PX`         | The value is a `&lt;length&gt;` in pixels. The value can be obtained by using the `getFloatValue()` method.                                                    |
    | `CSS_RAD`        | The value is an `&lt;angle&gt;` in radians. The value can be obtained by using the `getFloatValue()` method.                                                   |
    | `CSS_RECT`       | The value is a `rect()` function. The value can be obtained by using the `getRectValue()` method.                                          |
    | `CSS_RGBCOLOR`   | The value is an `&lt;color&gt;`. The value can be obtained by using the `getRGBColorValue()` method.                                                           |
    | `CSS_S`          | The value is a `&lt;time&gt;` in seconds. The value can be obtained by using the `getFloatValue()` method.                                                     |
    | `CSS_STRING`     | The value is a `&lt;string&gt;`. The value can be obtained by using the `getStringValue()` method.                                                             |
    | `CSS_UNKNOWN`    | The value is not a recognized CSS2 value. The value can only be obtained by using the `cssText` attribute.                                 |
    | `CSS_URI`        | The value is a `&lt;url&gt;`. The value can be obtained by using the `getStringValue()` method.                                                   |

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSPrimitiveValue. Licence: CC BY-SA 2.5, code examples CC0.
