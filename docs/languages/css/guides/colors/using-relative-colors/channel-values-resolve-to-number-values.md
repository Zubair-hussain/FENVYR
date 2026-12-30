# Using relative colors: Channel values resolve to <number> values

To make channel value calculations work in relative colors, all origin color channel values resolve to appropriate `&lt;number&gt;` values. For example, in the `lch()` examples above, we are calculating new lightness values by adding or subtracting numbers from the origin color's `l` channel value. If we tried to do `calc(l + 20%)`, that would result in an invalid color — `l` is a `<number>` and cannot have a `&lt;percentage&gt;` added to it.

- Channel values originally specified as a `<percentage>` resolve to a `<number>` appropriate for the output color function.
- Channel values originally specified as a `hue` angle resolve to a number of degrees in a range of `0` to `360`, inclusive.

Check the different [color function pages](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Colors#functions) for the specifics of what their origin channel values resolve to.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Colors/Using_relative_colors. Licence: CC BY-SA 2.5, code examples CC0.
