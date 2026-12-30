# Decorators: Decorators

A _Decorator_ is a special kind of declaration that can be attached to a [class declaration](#class-decorators), [method](#method-decorators), [accessor](#accessor-decorators), [property](#property-decorators), or [parameter](#parameter-decorators).
Decorators use the form `@expression`, where `expression` must evaluate to a function that will be called at runtime with information about the decorated declaration.

For example, given the decorator `@sealed` we might write the `sealed` function as follows:

```ts
function sealed(target) {
  // do something with 'target' ...
}
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/reference/Decorators.html. Licence: CC BY 4.0, code MIT.
