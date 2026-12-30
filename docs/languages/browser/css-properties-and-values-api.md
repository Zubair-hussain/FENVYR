# CSS Properties and Values API

The **CSS Properties and Values API** — part of the [CSS Houdini](https://developer.mozilla.org/en-US/docs/Web/API/Houdini_APIs) umbrella of APIs — allows developers to explicitly define their [CSS custom properties](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/--*), allowing for property type checking, default values, and properties that do or do not inherit their value.

## Interfaces

- `CSS.registerProperty`
  - : Defines how a browser should parse [CSS custom properties](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/--*). Access this interface through `CSS.registerProperty` in [JavaScript](https://developer.mozilla.org/en-US/docs/Web/JavaScript).
- `@property`
  - : Defines how a browser should parse [CSS custom properties](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/--*). Access this interface through `@property` [at-rule](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/At-rules) in [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS).

## Examples

The following will register a [custom property](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/--*) named `--my-color` using `CSS.registerProperty` in [JavaScript](https://developer.mozilla.org/en-US/docs/Web/JavaScript). `--my-color` will use the CSS color syntax, it will have a default value of `#c0ffee`, and it will not inherit its value:

```js
window.CSS.registerProperty({
  name: "--my-color",
  syntax: "<color>",
  inherits: false,
  initialValue: "#c0ffee",
});
```

The same registration can take place in [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) using the `@property` [at-rule](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/At-rules):

```css
@property --my-color {
  syntax: "<color>";
  inherits: false;
  initial-value: #c0ffee;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSS_Properties_and_Values_API. Licence: CC BY-SA 2.5, code examples CC0.
