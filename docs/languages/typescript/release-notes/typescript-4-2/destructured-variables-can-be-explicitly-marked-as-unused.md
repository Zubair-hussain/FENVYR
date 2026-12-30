# Smarter Type Alias Preservation: Destructured Variables Can Be Explicitly Marked as Unused

Thanks to another pull request from [Alex Tarasyuk](https://github.com/a-tarasyuk), you can now mark destructured variables as unused by prefixing them with an underscore (the `_` character).

```ts
let [_first, second] = getValues();
```

Previously, if `_first` was never used later on, TypeScript would issue an error under [`noUnusedLocals`](/tsconfig#noUnusedLocals).
Now, TypeScript will recognize that `_first` was intentionally named with an underscore because there was no intent to use it.

For more details, take a look at [the full change](https://github.com/microsoft/TypeScript/pull/41378).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 4.2.html. Licence: CC BY 4.0, code MIT.
