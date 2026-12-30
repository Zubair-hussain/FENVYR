# Installation: Troubleshooting

### Opting out specific components

If a component is causing issues after compilation, you can temporarily opt it out using the `"use no memo"` directive:

```js
function ProblematicComponent() {
  "use no memo";
  // Component code here
}
```

This tells the compiler to skip optimization for this specific component. You should fix the underlying issue and remove the directive once resolved.

For more troubleshooting help, see the [debugging guide](/learn/react-compiler/debugging).

---
Source: React documentation by Meta, https://react.dev/learn/react-compiler/installation. Licence: CC BY 4.0.
