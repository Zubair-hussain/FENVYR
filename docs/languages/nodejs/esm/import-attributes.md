# Modules: ECMAScript modules: Import attributes

[Import attributes][Import Attributes MDN] are an inline syntax for module import
statements to pass on more information alongside the module specifier.

```js
import fooData from './foo.json' with { type: 'json' };

const { default: barData } =
  await import('./bar.json', { with: { type: 'json' } });
```

Node.js only supports the `type` attribute, for which it supports the following values:

| Attribute `type` | Needed for       |
| ---------------- | ---------------- |
| `'json'`         | [JSON modules][] |
| `'text'`         | [Text modules][] |

The `type: 'json'` attribute is mandatory when importing JSON modules.
The `type: 'text'` attribute is mandatory when importing text modules.

---
Source: Node.js documentation, https://nodejs.org/api/esm.html. Licence: MIT.
