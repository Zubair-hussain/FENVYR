# Support `number` and `symbol` named properties with `keyof` and mapped types: New --resolveJsonModule

Often in Node.js applications a `.json` is needed. With TypeScript 2.9, [`resolveJsonModule`](/tsconfig#resolveJsonModule) allows for importing, extracting types from and generating `.json` files.

##### Example

```ts
// settings.json

{
    "repo": "TypeScript",
    "dry": false,
    "debug": false
}
```

```ts
// a.ts

import settings from "./settings.json";

settings.debug === true; // OK
settings.dry === 2; // Error: Operator '===' cannot be applied boolean and number
```

```json
// tsconfig.json

{
  "compilerOptions": {
    "module": "commonjs",
    "resolveJsonModule": true,
    "esModuleInterop": true
  }
}
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 2.9.html. Licence: CC BY 4.0, code MIT.
