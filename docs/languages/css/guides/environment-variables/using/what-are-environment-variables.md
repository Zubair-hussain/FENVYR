# Using environment variables: What are environment variables?

CSS environment variables are global variables; globally scoped to the entire document. They are defined by the user agent. Environment variables are special values provided by the browser or operating system that help your styles adapt to the user's device or context. They are accessed using the `env()` function.

Environment variables work similarly to [custom properties](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/--*) and the `var()` function, but are globally defined and scoped. This means they are always scoped to the entire document, unlike custom properties, which are scoped to elements. In addition, environment variables are read-only, whereas custom properties are mutable.

Similar to custom properties, environment variables are case-sensitive. Unlike custom properties, which cannot be used outside of declarations, the `env()` function can be used in place of any part of a property value, or any part of a descriptor (for example, in [Media query rules](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media)).

### History

Apple first introduced environment variables in the iOS Safari browser to enable developers to optimize layouts for irregular device displays. Examples include those with notches and curved edges. The original `safe-area-inset-*` environment variables allow developers to place content in a safe area of the viewport regardless of what device or browser the user has.

### Use cases

Common issues that can be solved by using environment variables include:

- Device notifications covering up sections of the app user interface.
- Handling viewport size changes when dynamic keyboards are shown and hidden.
- Positioning elements where the title bar would have been on [progressive web apps](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps) (PWAs) once they are installed and ensuring that content stays clear of the window control buttons. This is especially an issue on desktop browsers.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Environment_variables/Using. Licence: CC BY-SA 2.5, code examples CC0.
