# console: groupCollapsed() static method

The **`console.groupCollapsed()`** static method creates a new inline group in the console. Unlike `console.group()`, however, the new group is created collapsed. The user will need to use the disclosure button next to it to expand it, revealing the entries created in the group.

Call `console.groupEnd()` to back out to the parent group.

See [Using groups in the console](https://developer.mozilla.org/en-US/docs/Web/API/console#using_groups_in_the_console) in the `console` documentation for details and examples.

## Syntax

```js
console.groupCollapsed()
console.groupCollapsed(label)
```

### Parameters

- `label` (optional)
  - : Label for the group.

### Return value

None (`undefined`).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/console/groupCollapsed_static. Licence: CC BY-SA 2.5, code examples CC0.
