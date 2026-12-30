# NavigationTransition

The **`NavigationTransition`** interface of the `Navigation API` represents an ongoing navigation — a navigation that hasn't yet reached the `navigatesuccess` or `navigateerror` stage.

It is accessed via the `Navigation.transition` property.
Note that this property is only populated while the [`intercept()`](https://developer.mozilla.org/en-US/docs/Web/API/NavigateEvent/intercept) handler is unresolved (i.e., during a [navigation interception](https://developer.mozilla.org/en-US/docs/Web/API/Navigation/navigate_event#handling_a_navigation_using_intercept)), and is otherwise `null`.

## Instance properties

- `committed` (read-only)
  - : Returns a `Promise` that fulfills when `Navigation.currentEntry` is updated and the new URL is displayed in the browser, marking the navigation as committed.
- `finished` (read-only)
  - : Returns a `Promise` that fulfills at the same time the `navigatesuccess` event fires, or rejects at the same time the `navigateerror` event fires.
- `from` (read-only)
  - : Returns the `NavigationHistoryEntry` that the transition is coming from.
- `navigationType` (read-only)
  - : Returns the type of the ongoing navigation.
- `to` (read-only)
  - : Returns the `NavigationDestination` that the transition is navigating to.

## Examples

```js
async function cleanupNavigation() {
  await navigation.transition.finished;
  // Navigation has completed successfully
  // Cleanup any ongoing monitoring
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/NavigationTransition. Licence: CC BY-SA 2.5, code examples CC0.
