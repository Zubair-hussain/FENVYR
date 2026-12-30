# Using CSS custom functions: Function basics

A basic CSS custom function definition looks like this:

```css
@function --half-opacity() {
  result: 0.5;
}
```

After the `@function` syntax, we define a name for the function: `--half-opacity`. This must be a `&lt;dashed-ident>` type — it must start with a double-dash, and is case-sensitive. The function name is immediately followed by a set of parentheses (`()`) and a set of curly braces (`{}`).

> [!NOTE]
> If multiple CSS functions are given the same name, the function in the stronger cascade `@layer` wins. If all of them are in the same layer, the function defined last in the source order wins.

Inside the curly braces is the function **body**, which is where the function logic is defined. This can contain multiple declarations, including custom properties (which will be locally scoped to the function body), at-rules such as `@media`, and the [`result`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@function#result_2) descriptor. The value of the `result` descriptor is evaluated to determine the value returned by the function.

Here, we are setting `result` to the value `0.5`: the `--half-opacity()` function will always return `0.5`.

### Why "result" and not "return"?

The `result` descriptor sounds similar in functionality to the JavaScript function [`return`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/return) statement. However, `return` is not used in CSS functions. This is because, unlike JavaScript `return` statements, CSS functions do not return a value as soon as a `result` declaration is reached.

The body of a CSS function is evaluated from start to finish. If there are multiple `result` declarations included in the body, the last one in the source order overrides the earlier ones.

### Calling a CSS function

A CSS function can be called in place of any suitable property value using the `&lt;dashed-function>` syntax, which consists of the function name followed by parentheses containing the arguments to pass to the function, if any. For example, we can call our `--half-opacity()` function like this:

```css
h2 {
  opacity: --half-opacity();
}
```

Since this function always returns the value `0.5`, the previous declaration is the equivalent of `opacity: 0.5`. This isn't very useful. You might as well just use a custom property, or the literal value `0.5`.

Let's move on to look at how we can use CSS functions.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Custom_functions_and_mixins/Using_custom_functions. Licence: CC BY-SA 2.5, code examples CC0.
