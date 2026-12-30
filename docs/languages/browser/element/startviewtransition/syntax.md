# Element: startViewTransition() method: Syntax

```js
startViewTransition()
startViewTransition(updateCallback)
startViewTransition(options)
```

### Parameters

- `updateCallback` (optional)
  - : A callback function invoked to update the element's DOM tree during the SPA view transition process. It returns a `Promise`. The callback is invoked once the API has taken a snapshot of the current page. When the promise returned by the callback fulfills, the view transition begins in the next frame. If the promise returned by the callback rejects, the transition is abandoned.
- `options` (optional)
  - : An object containing options to configure the view transition. It can include the following properties:
    - `update` (optional)
      - : The same `updateCallback` function described above. Defaults to `null`.
    - `types` (optional)
      - : An array of strings representing the types applied to the view transition. [View transition types](https://developer.mozilla.org/en-US/docs/Web/API/View_Transition_API/Using_types) enable selective application of CSS styles or JavaScript logic based on the type of transition occurring. Defaults to an empty array.

### Return value

A `ViewTransition` object instance.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/startViewTransition. Licence: CC BY-SA 2.5, code examples CC0.
