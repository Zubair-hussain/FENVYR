# Element: activeViewTransition property

> This is experimental.

The **`activeViewTransition`** read-only property of the `Element` interface returns a `ViewTransition` instance representing the [view transition](https://developer.mozilla.org/en-US/docs/Web/API/View_Transition_API) currently active on an element. It provides a consistent way to access an active [element-scoped view transition](https://developer.mozilla.org/en-US/docs/Web/API/View_Transition_API/Using_element-scoped) without needing to save a reference to it for later.

An element-scoped `ViewTransition` can also be accessed via the return value of `Element.startViewTransition()`.

## Value

A `ViewTransition` or `null` if the element has no active view transition.

## Examples

### Basic usage

This snippet shows how to use `activeViewTransition` to retrieve a reference to an ongoing view transition.

```js
const myElement = document.querySelector(".my-element");

// ...

function handleVT() {
  const vt = myElement.startViewTransition(() => {
    updateDOMSomehow();
  });
}

// Returns a reference to vt if the transition is still ongoing
myElement.activeViewTransition;
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/activeViewTransition. Licence: CC BY-SA 2.5, code examples CC0.
