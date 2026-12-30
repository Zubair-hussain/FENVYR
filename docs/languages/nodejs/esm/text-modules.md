# Modules: ECMAScript modules: Text modules

> Stability: 1.2 - Release candidate

Text modules can be disabled with the [`--no-experimental-import-text`][] flag.

Text files can be referenced by `import`:

```js
import message from './message.txt' with { type: 'text' };
```

The `with { type: 'text' }` syntax is mandatory; see [Import Attributes][].

The imported text only exposes a `default` export whose value is the module
source as a string.

<i id="esm_experimental_wasm_modules"></i>

---
Source: Node.js documentation, https://nodejs.org/api/esm.html. Licence: MIT.
