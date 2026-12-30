# Navigator: userActivation property

The read-only **`userActivation`** property of the `Navigator` interface returns a `UserActivation` object which contains information about the current window's user activation state.

## Value

A `UserActivation` object.

## Examples

### Checking if a user gesture was recently performed

Use `UserActivation.isActive` to check whether the user is currently interacting with the page (Transient activation).

```js
if (navigator.userActivation.isActive) {
  // proceed to request playing media, for example
}
```

### Checking if a user gesture was ever performed

Use `UserActivation.hasBeenActive` to check whether the user has ever interacted with the page (Sticky activation).

```js
if (navigator.userActivation.hasBeenActive) {
  // proceed with auto-playing an animation, for example
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/userActivation. Licence: CC BY-SA 2.5, code examples CC0.
