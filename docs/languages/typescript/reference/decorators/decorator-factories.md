# Decorators: Decorator Factories

If we want to customize how a decorator is applied to a declaration, we can write a decorator factory.
A _Decorator Factory_ is simply a function that returns the expression that will be called by the decorator at runtime.

We can write a decorator factory in the following fashion:

```ts
function color(value: string) {
  // this is the decorator factory, it sets up
  // the returned decorator function
  return function (target) {
    // this is the decorator
    // do something with 'target' and 'value'...
  };
}
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/reference/Decorators.html. Licence: CC BY 4.0, code MIT.
