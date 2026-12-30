# Registering custom properties in CSS: Registering and using custom properties

In this example, we will define two custom properties: `--item-size` and `--item-color`. We'll then use these custom properties to define the size (width and height) and background color of the three following items.

```html
<div class="container">
  <div class="item one">Item one</div>
  <div class="item two">Item two</div>
  <div class="item three">Item three</div>
</div>
```

Here we use the CSS `@property` at-rule to define the `--item-size` custom property. We set its initial value to `40%` and limit valid values to `percentage` values only. This means that when this property is used to size an element, the element's size will always be relative to its parent's size. The property is inheritable.

```css
@property --item-size {
  syntax: "<percentage>";
  inherits: true;
  initial-value: 40%;
}
```

You can also use [JavaScript](https://developer.mozilla.org/en-US/docs/Web/JavaScript) to register properties. JavaScript's `CSS.registerProperty()` method is equivalent to the `@property` at-rule. Here we defined our second custom property, `--item-color`, to have an initial value of `aqua`, to accept only `&lt;color&gt;` values, and to not be inherited.

```js
window.CSS.registerProperty({
  name: "--item-color",
  syntax: "<color>",
  inherits: false,
  initialValue: "aqua",
});
```

See the [JavaScript API guide to registering custom properties](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Properties_and_Values_API/guide) for more information.

### Using registered custom properties

We can assign new values to registered properties. Here, we set custom property values on the parent container, then set custom property values on the items themselves. The values set on `two` are valid while the values set on `three` are invalid.

```css
.container {
  --item-size: 20%;
  --item-color: orange;
}
.two {
  --item-size: initial;
  --item-color: inherit;
}
.three {
  --item-size: 1000px;
  --item-color: xyz;
}
```

We use the two custom properties as values for the items' `width`, `height`, and `background-color` properties:

```css
.item {
  width: var(--item-size);
  height: var(--item-size);
  background-color: var(--item-color);
}
```

```css
.container {
  display: flex;
  height: 200px;
  border: 1px dashed black;
}
```

### Inheritance

The `inherits` descriptor controls whether or not the registered CSS custom property inherits by default.

In our example, the size property was set to be inheritable; the color was not. The two custom properties, `--item-size: 20%` and `--item-color: orange;` were set on the `container` parent, overriding the `40%` and `aqua` default values set when these custom properties were defined.

For item one, none of these custom properties were set. Because the `--item-size` is inheritable, the value `20%` set on its parent `container` was inherited and used. The property `--item-color` was not inheritable, so the value `orange` set on the parent was not considered. Instead, the default initial value `aqua` was used.

The `inherits` descriptor is a required descriptor; if it were missing or invalid, the entire `@property` rule would have been invalid and ignored.

### Valid and invalid values

A benefit of registering your custom properties (versus using simple declarations) is that they can be set to be reassigned only to valid values. The `syntax` descriptor defines which values are valid. Any declaration with a value that doesn't meet those constraints will be ignored.

For item two, CSS global keywords were set for both custom properties. The CSS global keyword values — `initial`, `inherit`, `unset`, `revert`, and `revert-layer` — are valid values for all value types and therefore valid no matter the `syntax` descriptor value. The `--item-size` was set to `initial` and therefore used the `initial-value: 40%;` set in the `@property` declaration. The `--item-color` was set to `inherit`, explicitly inheriting the `orange` value from its parent even though the custom property was set to otherwise not be inherited. This is why item two was orange.

For item three, the `--item-size` value was set to `1000px`. While `1000px` is a `length` value, the `@property` declaration requires the value be a `<percentage>`, so the declaration was not valid and was ignored, meaning the inheritable `20%` set on the parent was used. The `xyz` value was also invalid. As `registerProperty()` set `--item-color` to not be inherited, the default initial value of `aqua` was used and not the parent's `orange` value.

### Animating custom property values

Registered CSS custom properties offer a performance edge because they are treated as typed data rather than strings, providing the browser's rendering engine with a defined syntax and inheritance rules. The browser parses the defined syntax once; when that variable is used elsewhere, the type and internal representation are already known, so it doesn't need to be re-parsed.

Because non-registered custom properties are just strings, the browser cannot interpolate them, so it cannot smoothly animate them. Instead, non-registered custom property values are animated discretely. Registered variables can be interpolated and therefore animated; their interpolation calculations are offloaded to the GPU, which is more performant than animations done on the main thread.

See [Animating a custom property value](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@property#animating_a_custom_property_value) for an animation example.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Properties_and_values_API/Registering_properties. Licence: CC BY-SA 2.5, code examples CC0.
