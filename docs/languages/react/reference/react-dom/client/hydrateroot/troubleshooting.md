# hydrateRoot: Troubleshooting

### I'm getting an error: "You passed a second argument to root.render"

A common mistake is to pass the options for `hydrateRoot` to `root.render(...)`:

Warning: You passed a second argument to root.render(...) but it only accepts one argument.

To fix, pass the root options to `hydrateRoot(...)`, not `root.render(...)`:
```js
// 🚩 Wrong: root.render only takes one argument.
root.render(App, {onUncaughtError});

// ✅ Correct: pass options to createRoot.
const root = hydrateRoot(container, <App />, {onUncaughtError});
```

---
Source: React documentation by Meta, https://react.dev/reference/react-dom/client/hydrateRoot. Licence: CC BY 4.0.
