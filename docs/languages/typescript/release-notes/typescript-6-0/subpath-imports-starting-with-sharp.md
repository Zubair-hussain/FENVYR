# Less Context-Sensitivity on `this`-less Functions: Subpath Imports Starting with #/

When Node.js added support for modules, it added a feature called ["subpath imports"](https://nodejs.org/api/packages.html#subpath-imports).
This is basically [a field called `imports`](https://nodejs.org/api/packages.html#imports) which allows packages to create internal aliases for modules within their package.

```json
{
    "name": "my-package",
    "type": "module",
    "imports": {
        "#root/*": "./dist/*"
    }
}
```

This allows modules in `my-package` to import from paths starting with `#root/`

```js
import * as utils from "#root/utils.js";
```

instead of using a relative path like the following.

```js
import * as utils from "../../utils.js";
```

One minor annoyance with this feature has been that developers always had to write *something* after the `#` when specifying a subpath import.
Here, we used `root`, but it is a bit useless since there is no directory we're mapping over other than `./dist/`

Developers who have used bundlers are also accustomed to using path-mapping to avoid long relative paths.
A familiar convention with bundlers has been to use a simple `@/` as the prefix.
Unfortunately, subpath imports could not start with `#/` at all, leading to a lot of confusion for developers trying to adopt them in their projects.

But more recently, [Node.js added support for subpath imports starting with `#/`](https://github.com/nodejs/node/pull/60864).
This allows packages to use a simple `#/` prefix for their subpath imports without needing to add an extra segment.

```json
{
    "name": "my-package",
    "type": "module",
    "imports": {
        "#/*": "./dist/*"
    }
}
```

This is supported in newer Node.js 20 releases, and so TypeScript now supports it under the options `nodenext` and `bundler` for the `--moduleResolution` setting.

This work was done thanks to [magic-akari](https://github.com/magic-akari), and [the implementing pull request can be found here](https://github.com/microsoft/TypeScript/pull/62844).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 6.0.html. Licence: CC BY 4.0, code MIT.
