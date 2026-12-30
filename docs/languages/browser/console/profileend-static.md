# console: profileEnd() static method

> This is not standard.

The **`console.profileEnd()`** static method stops recording a profile previously started with `console.profile()`.

You can optionally supply an argument to name the profile. Doing so enables you to stop only that profile if you have multiple profiles being recorded.

- If `console.profileEnd()` is passed a profile name, and it matches the name of a profile being recorded, then that profile is stopped.
- If `console.profileEnd()` is passed a profile name and it does not match the name of a profile being recorded, no changes will be made.
- If `console.profileEnd()` is not passed a profile name, the most recently started profile is stopped.

## Syntax

```js
console.profileEnd(profileName)
```

### Parameters

- `profileName` (optional)
  - : The name to give the profile.

### Return value

None (`undefined`).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/console/profileEnd_static. Licence: CC BY-SA 2.5, code examples CC0.
