# console: profile() static method

> This is not standard.

The **`console.profile()`** static method starts recording a performance profile (for example, the [Firefox performance tool](https://firefox-source-docs.mozilla.org/devtools-user/performance/index.html)).

You can optionally supply an argument to name the profile and this then enables you to stop only that profile if multiple profiles being recorded. See `console.profileEnd()` to see how this argument is interpreted.

To stop recording call `console.profileEnd()`.

## Syntax

```js
console.profile(profileName)
```

### Parameters

- `profileName` (optional)
  - : The name to give the profile.

### Return value

None (`undefined`).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/console/profile_static. Licence: CC BY-SA 2.5, code examples CC0.
