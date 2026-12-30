# Disallowed Nullish and Truthy Checks: Notable Behavioral Changes

This section highlights a set of noteworthy changes that should be acknowledged and understood as part of any upgrade.
Sometimes it will highlight deprecations, removals, and new restrictions.
It can also contain bug fixes that are functionally improvements, but which can also affect an existing build by introducing new errors.

### `lib.d.ts`

Types generated for the DOM may have an impact on type-checking your codebase.
For more information, [see linked issues related to DOM and `lib.d.ts` updates for this version of TypeScript](https://github.com/microsoft/TypeScript/issues/58764).

### `.tsbuildinfo` is Always Written

To enable `--build` to continue building projects even if there are intermediate errors in dependencies, and to support `--noCheck` on the command line, TypeScript now always emits a `.tsbuildinfo` file for any project in a `--build` invocation.
This happens regardless of whether `--incremental` is actually on.
[See more information here](https://github.com/microsoft/TypeScript/pull/58626).

### Respecting File Extensions and `package.json` from within `node_modules`

Before Node.js implemented support for ECMAScript modules in v12, there was never a good way for TypeScript to know whether `.d.ts` files it found in `node_modules` represented JavaScript files authored as CommonJS or ECMAScript modules.
When the vast majority of npm was CommonJS-only, this didn't cause many problems - if in doubt, TypeScript could just assume that everything behaved like CommonJS.
Unfortunately, if that assumption was wrong it could allow unsafe imports:

```ts
// node_modules/dep/index.d.ts
export declare function doSomething(): void;

// index.ts
// Okay if "dep" is a CommonJS module, but fails if
// it's an ECMAScript module - even in bundlers!
import dep from "dep";
dep.doSomething();
```

In practice, this didn't come up very often.
But in the years since Node.js started supporting ECMAScript modules, the share of ESM on npm has grown.
Fortunately, Node.js also introduced a mechanism that can help TypeScript determine if a file is an ECMAScript module or a CommonJS module: the `.mjs` and `.cjs` file extensions and the `package.json` `"type"` field.
TypeScript 4.7 added support for understanding these indicators, as well as authoring `.mts` and `.cts` files;
however, TypeScript would *only* read those indicators under `--module node16` and `--module nodenext`, so the unsafe import above was still a problem for anyone using `--module esnext` and `--moduleResolution bundler`, for example.

To solve this, TypeScript 5.6 collects module format information and uses it to resolve ambiguities like the one in the example above in _all_ `module` modes (except `amd`, `umd`, and `system`).
Format-specific file extensions (`.mts` and `.cts`) are respected anywhere they're found, and the `package.json` `"type"` field is consulted inside `node_modules` dependencies, regardless of the `module` setting.
Previously, it was technically possible to produce CommonJS output into a `.mjs` file or vice versa:

```ts
// main.mts
export default "oops";

// $ tsc --module commonjs main.mts
// main.mjs
Object.defineProperty(exports, "__esModule", { value: true });
exports.default = "oops";
```

Now, `.mts` files never emit CommonJS output, and `.cts` files never emit ESM output.

Note that much of this behavior was provided in pre-release versions of TypeScript 5.5 ([implementation details here](https://github.com/microsoft/TypeScript/pull/57896)), but in 5.6 this behavior is only extended to files within `node_modules`.

More details are available [on the change here](https://github.com/microsoft/TypeScript/pull/58825).

### Correct `override` Checks on Computed Properties

Previously, computed properties marked with `override` did not correctly check for the existence of a base class member.
Similarly, if you used `noImplicitOverride`, you would not get an error if you *forgot* to add an `override` modifier to a computed property.

TypeScript 5.6 now correctly checks computed properties in both cases.

```ts
const foo = Symbol("foo");
const bar = Symbol("bar");

class Base {
    [bar]() {}
}

class Derived extends Base {
    override [foo]() {}
//           ~~~~~
// error: This member cannot have an 'override' modifier because it is not declared in the base class 'Base'.

    [bar]() {}
//  ~~~~~
// error under noImplicitOverride: This member must have an 'override' modifier because it overrides a member in the base class 'Base'.
}
```

This fix was contributed thanks to [Oleksandr Tarasiuk](https://github.com/a-tarasyuk) in [this pull request](https://github.com/microsoft/TypeScript/pull/57146).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.6.html. Licence: CC BY 4.0, code MIT.
