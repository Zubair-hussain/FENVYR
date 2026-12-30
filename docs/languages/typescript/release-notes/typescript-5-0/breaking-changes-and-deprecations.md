# Decorators: Breaking Changes and Deprecations

### Runtime Requirements

TypeScript now targets ECMAScript 2018.
For Node users, that means a minimum version requirement of at least Node.js 10 and later.

### `lib.d.ts` Changes

Changes to how types for the DOM are generated might have an impact on existing code.
Notably, certain properties have been converted from `number` to numeric literal types, and properties and methods for cut, copy, and paste event handling have been moved across interfaces.

### API Breaking Changes

In TypeScript 5.0, we moved to modules, removed some unnecessary interfaces, and made some correctness improvements.
For more details on what's changed, see our [API Breaking Changes](https://github.com/microsoft/TypeScript/wiki/API-Breaking-Changes) page.

### Forbidden Implicit Coercions in Relational Operators

Certain operations in TypeScript will already warn you if you write code which may cause an implicit string-to-number coercion:

```ts
function func(ns: number | string) {
  return ns * 4; // Error, possible implicit coercion
}
```

In 5.0, this will also be applied to the relational operators `>`, `<`, `<=`, and `>=`:

```ts
function func(ns: number | string) {
  return ns > 4; // Now also an error
}
```

To allow this if desired, you can explicitly coerce the operand to a `number` using `+`:

```ts
function func(ns: number | string) {
  return +ns > 4; // OK
}
```

This [correctness improvement](https://github.com/microsoft/TypeScript/pull/52048) was contributed courtesy of [Mateusz Burzyński](https://github.com/Andarist).

### Enum Overhaul

TypeScript has had some long-standing oddities around `enum`s ever since its first release.
In 5.0, we're cleaning up some of these problems, as well as reducing the concept count needed to understand the various kinds of `enum`s you can declare.

There are two main new errors you might see as part of this.
The first is that assigning an out-of-domain literal to an `enum` type will now error as one might expect:

```ts
enum SomeEvenDigit {
    Zero = 0,
    Two = 2,
    Four = 4
}

// Now correctly an error
let m: SomeEvenDigit = 1;
```

The other is that declaration of certain kinds of indirected mixed string/number `enum` forms would, incorrectly, create an all-number `enum`:

```ts
enum Letters {
    A = "a"
}
enum Numbers {
    one = 1,
    two = Letters.A
}

// Now correctly an error
const t: number = Numbers.two;
```

You can [see more details in relevant change](https://github.com/microsoft/TypeScript/pull/50528).

### More Accurate Type-Checking for Parameter Decorators in Constructors Under `--experimentalDecorators`

TypeScript 5.0 makes type-checking more accurate for decorators under `--experimentalDecorators`.
One place where this becomes apparent is when using a decorator on a constructor parameter.

```ts
export declare const inject:
  (entity: any) =>
    (target: object, key: string | symbol, index?: number) => void;

export class Foo {}

export class C {
    constructor(@inject(Foo) private x: any) {
    }
}
```

This call will fail because `key` expects a `string | symbol`, but constructor parameters receive a key of `undefined`.
The correct fix is to change the type of `key` within `inject`.
A reasonable workaround if you're using a library that can't be upgraded is is to wrap `inject` in a more type-safe decorator function, and use a type-assertion on `key`.

For more details, [see this issue](https://github.com/microsoft/TypeScript/issues/52435).

### Deprecations and Default Changes

In TypeScript 5.0, we've deprecated the following settings and setting values:

* `--target: ES3`
* `--out`
* `--noImplicitUseStrict`
* `--keyofStringsOnly`
* `--suppressExcessPropertyErrors`
* `--suppressImplicitAnyIndexErrors`
* `--noStrictGenericChecks`
* `--charset`
* `--importsNotUsedAsValues`
* `--preserveValueImports`
* `prepend` in project references

These configurations will continue to be allowed until TypeScript 5.5, at which point they will be removed entirely, however, you will receive a warning if you are using these settings.
In TypeScript 5.0, as well as future releases 5.1, 5.2, 5.3, and 5.4, you can specify `"ignoreDeprecations": "5.0"` to silence those warnings.
We'll also shortly be releasing a 4.9 patch to allow specifying `ignoreDeprecations` to allow for smoother upgrades.
Aside from deprecations, we've changed some settings to better improve cross-platform behavior in TypeScript.

`--newLine`, which controls the line endings emitted in JavaScript files, used to be inferred based on the current operating system if not specified.
We think builds should be as deterministic as possible, and Windows Notepad supports line-feed line endings now, so the new default setting is `LF`.
The old OS-specific inference behavior is no longer available.

`--forceConsistentCasingInFileNames`, which ensured that all references to the same file name in a project agreed in casing, now defaults to `true`.
This can help catch differences issues with code written on case-insensitive file systems.

You can leave feedback and view more information on the [tracking issue for 5.0 deprecations](https://github.com/microsoft/TypeScript/issues/51909)

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.0.html. Licence: CC BY 4.0, code MIT.
