# Conditional Types: Per-file JSX factories

TypeScript 2.8 adds support for a per-file configurable JSX factory name using `@jsx dom` pragma.
JSX factory can be configured for a compilation using [`jsxFactory`](/tsconfig#jsxFactory) (default is `React.createElement`). With TypeScript 2.8 you can override this on a per-file-basis by adding a comment to the beginning of the file.

##### Example

```ts
/** @jsx dom */
import { dom } from "./renderer";
<h></h>;
```

Generates:

```js
var renderer_1 = require("./renderer");
renderer_1.dom("h", null);
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 2.8.html. Licence: CC BY 4.0, code MIT.
