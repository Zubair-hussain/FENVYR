# Less Context-Sensitivity on `this`-less Functions: New Types for Temporal

The long-awaited [Temporal proposal](https://github.com/tc39/proposal-temporal) has reached stage 4 and will be part of a future ECMAScript standard.
TypeScript 6.0 now includes built-in types for the Temporal API, so you can start using it in your TypeScript code today via `--target esnext` or `"lib": ["esnext"]` (or the more-granular `esnext.temporal`).

```ts
let yesterday = Temporal.Now.instant().subtract({
    hours: 24,
});

let tomorrow = Temporal.Now.instant().add({
    hours: 24,
});

console.log(`Yesterday: ${yesterday}`);
console.log(`Tomorrow: ${tomorrow}`);
```

Temporal is already usable in several runtimes, and with stage 4 status it is now officially part of the JavaScript language.
[Documentation on the Temporal APIs is available on MDN](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Temporal).

[This work](https://github.com/microsoft/TypeScript/pull/62628) was contributed thanks to GitHub user [Renegade334](https://github.com/Renegade334).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 6.0.html. Licence: CC BY 4.0, code MIT.
