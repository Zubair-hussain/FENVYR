# Registering custom properties in CSS: The @property and descriptors

The `@property` rule enables custom property registration directly inside stylesheets without requiring any JavaScript. Valid `@property` rules produce registered custom properties, producing the same effect as calling `registerProperty()` with equivalent parameters.

The custom property name is a `dashed-ident` that starts with `--` and is followed by a valid, user-defined identifier. It is case-sensitive. The declaration includes up to three descriptors: `syntax`, `inherits`, and `initial-value`.

In this example, we create a `--rotation` custom property.

```css
@property --rotation {
  syntax: "<angle>";
  inherits: false;
  initial-value: 45deg;
}
```

### @property descriptors

For the `@property` rule to be valid, it must include both the `syntax` and `inherits` descriptors. The `initial-value` descriptor is optional.

- `syntax`
  - : The `syntax` descriptor is a string that describes the allowed value types for the registered custom property. The value of the descriptor may be a data type name, such as `<color>`, `<length>`, or `<number>`, with multipliers (`+`, `#`) and combinators (`|`), or a custom ident. In our example, the `--rotation` property is set to `<angle>`, meaning it can only be assigned an `angle` value.

- `inherits`
  - : The `inherits` descriptor is a boolean value that controls whether the custom property inherits by default: set it to `true` to have it inherit, `false` to not inherit. See [Registering and using custom properties](#registering_and_using_custom_properties) for an example of both values.

- `initial-value`
  - : The `@property` at-rule also accepts the `initial-value` descriptor. The value defines the starting value for the property. This descriptor is optional only if the value of the `syntax` descriptor is the universal syntax definition (that is, `syntax: "*"`). If the syntax has any other values, it is required and has to be a _computationally independent_ value, meaning the value can't be of a data-type that is dependent on another value, such as values with `%` or `em` units.

If either the `syntax` or `inherits` descriptor is missing, the entire `@property` rule is invalid and ignored. If the `initial-value` descriptor is required but omitted, the entire `@property` rule is invalid and ignored. Unknown descriptors are invalid and ignored, but do not invalidate the `@property` rule.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Properties_and_values_API/Registering_properties. Licence: CC BY-SA 2.5, code examples CC0.
