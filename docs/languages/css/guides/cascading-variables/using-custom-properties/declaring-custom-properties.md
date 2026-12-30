# Using CSS custom properties (variables): Declaring custom properties

In CSS, you can declare a custom property using two dashes as a prefix for the property name, or by using the `@property` at-rule.
The following sections describe how to use these two methods.

### Using a prefix of two dashes (`--`)

A custom property prefixed with two dashes begins with `--`, followed by the property name (e.g., `--my-property`), and a property value that can be any [valid CSS value](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/Styling_basics/Values_and_units).
Like any other property, this is written inside a ruleset.
The following example shows how to create a custom property `--main-bg-color` and uses a `named-color` value of `brown`:

```css
section {
  --main-bg-color: brown;
}
```

The selector given to the ruleset ([`<section>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/section) elements in the example above) defines the scope in which the custom property can be used.
For this reason, a common practice is to define custom properties on the `:root` pseudo-class, so that it can be referenced globally:

```css
:root {
  --main-bg-color: brown;
}
```

This doesn't always have to be the case: you maybe have a good reason for limiting the scope of your custom properties.

> [!NOTE]
> Custom property names are case sensitive — `--my-color` will be treated as a separate custom property to `--My-color`.

### Using the `@property` at-rule

The `@property` at-rule allows you to be more expressive with the definition of a custom property with the ability to associate a type with the property, set default values, and control inheritance.
The following example creates a custom property called `--logo-color` which expects a `&lt;color&gt;`:

```css
@property --logo-color {
  syntax: "<color>";
  inherits: false;
  initial-value: #c0ffee;
}
```

If you want to define or work with custom properties in JavaScript instead of directly in CSS, there is a corresponding API for this purpose.
You can read about how this works in the [CSS Properties and Values API](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Properties_and_Values_API) page.

### Referencing custom properties with `var()`

Regardless of which method you choose to define a custom property, you use them by referencing the property in a `var()` function in place of a standard property value:

```css
details {
  background-color: var(--main-bg-color);
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Cascading_variables/Using_custom_properties. Licence: CC BY-SA 2.5, code examples CC0.
