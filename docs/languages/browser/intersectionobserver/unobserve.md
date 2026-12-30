# IntersectionObserver: unobserve() method

The **`unobserve()`** method of the `IntersectionObserver` interface instructs the `IntersectionObserver` to stop observing the specified target element.

## Syntax

```js
unobserve(target)
```

### Parameters

- `target`
  - : The `Element` to cease observing.
    If the specified element isn't being observed, this method does nothing and no exception is thrown.

### Return value

None (`undefined`).

## Examples

This snippet shows an observer being created, an element being observed, and then being
unobserved.

```js
const observer = new IntersectionObserver(callback);
observer.observe(document.getElementById("elementToObserve"));

// …

observer.unobserve(document.getElementById("elementToObserve"));
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/IntersectionObserver/unobserve. Licence: CC BY-SA 2.5, code examples CC0.
