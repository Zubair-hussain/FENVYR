# Import attributes: Syntax

```js
import { names } from "module-name" with {};
import { names } from "module-name" with { key: "data" };
import { names } from "module-name" with { key: "data", key2: "data2" };
import { names } from "module-name" with { key: "data", key2: "data2", /* …, */ keyN: "dataN" };

export { names } from "module-name" with {};
export { names } from "module-name" with { key: "data" };
export { names } from "module-name" with { key: "data", key2: "data2" };
export { names } from "module-name" with { key: "data", key2: "data2", /* …, */ keyN: "dataN" };
```

### Parameters

- `keyN`
  - : An attribute key. Can be an identifier or a string literal. All keys must be unique and must be known to the runtime.
- `"dataN"`
  - : An attribute value. Must be a string literal.

### Exceptions

- `SyntaxError`
  - : An unsupported `key` was specified in a _static import_.

- `TypeError`
  - : An unsupported `key` was specified in a _dynamic import_.

Note that specifying an unsupported value for a supported key may also result in an exception in some cases, depending on the key.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Statements/import/with. Licence: CC BY-SA 2.5, code examples CC0.
