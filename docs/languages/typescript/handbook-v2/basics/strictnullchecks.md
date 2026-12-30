# The Basics: strictNullChecks

When [`strictNullChecks`](/tsconfig#strictNullChecks) is disabled, values like `null` and `undefined` are assignable to any other type.
This can make writing some code easier, but forgetting to handle `null` and `undefined` is the cause of countless bugs in the world - some consider it a [billion dollar mistake](https://www.youtube.com/watch?v=ybrQvs4x0Ps)!
With [`strictNullChecks`](/tsconfig#strictNullChecks) enabled (included in [`strict`](/tsconfig#strict), which is on by default), handling `null` and `undefined` is more explicit, and _spares_ us from worrying about whether we _forgot_ to handle `null` and `undefined`.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/handbook-v2/Basics.html. Licence: CC BY 4.0, code MIT.
