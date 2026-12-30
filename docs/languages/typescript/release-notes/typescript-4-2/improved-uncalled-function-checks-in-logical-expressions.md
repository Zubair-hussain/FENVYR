# Smarter Type Alias Preservation: Improved Uncalled Function Checks in Logical Expressions

Thanks to further improvements from [Alex Tarasyuk](https://github.com/a-tarasyuk), TypeScript's uncalled function checks now apply within `&&` and `||` expressions.

Under [`strictNullChecks`](/tsconfig#strictNullChecks), the following code will now error.

```ts
function shouldDisplayElement(element: Element) {
  // ...
  return true;
}

function getVisibleItems(elements: Element[]) {
  return elements.filter((e) => shouldDisplayElement && e.children.length);
  //                          ~~~~~~~~~~~~~~~~~~~~
  // This condition will always return true since the function is always defined.
  // Did you mean to call it instead.
}
```

For more details, [check out the pull request here](https://github.com/microsoft/TypeScript/issues/40197).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 4.2.html. Licence: CC BY 4.0, code MIT.
