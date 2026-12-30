# Control Flow Analysis of Aliased Conditions and Discriminants: Symbol and Template String Pattern Index Signatures

TypeScript lets us describe objects where every property has to have a certain type using _index signatures_.
This allows us to use these objects as dictionary-like types, where we can use string keys to index into them with square brackets.

For example, we can write a type with an index signature that takes `string` keys and maps to `boolean` values.
If we try to assign anything other than a `boolean` value, we'll get an error.

```ts
// @errors: 2322 2375
interface BooleanDictionary {
  [key: string]: boolean;
}

declare let myDict: BooleanDictionary;

// Valid to assign boolean values
myDict["foo"] = true;
myDict["bar"] = false;

// Error, "oops" isn't a boolean
myDict["baz"] = "oops";
```

While [a `Map` might be a better data structure here](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Map) (specifically, a `Map<string, boolean>`), JavaScript objects are often more convenient to use or just happen to be what we're given to work with.

Similarly, `Array<T>` already defines a `number` index signature that lets us insert/retrieve values of type `T`.

```ts
// @errors: 2322 2375
// This is part of TypeScript's definition of the built-in Array type.
interface Array<T> {
  [index: number]: T;

  // ...
}

let arr = new Array<string>();

// Valid
arr[0] = "hello!";

// Error, expecting a 'string' value here
arr[1] = 123;
```

Index signatures are very useful to express lots of code out in the wild;
however, until now they've been limited to `string` and `number` keys (and `string` index signatures have an intentional quirk where they can accept `number` keys since they'll be coerced to strings anyway).
That means that TypeScript didn't allow indexing objects with `symbol` keys.
TypeScript also couldn't model an index signature of some _subset_ of `string` keys - for example, an index signature which describes just properties whose names start with the text `data-`.

TypeScript 4.4 addresses these limitations, and allows index signatures for `symbol`s and template string patterns.

For example, TypeScript now allows us to declare a type that can be keyed on arbitrary `symbol`s.

```ts
// @errors: 2322 2375
interface Colors {
  [sym: symbol]: number;
}

const red = Symbol("red");
const green = Symbol("green");
const blue = Symbol("blue");

let colors: Colors = {};

// Assignment of a number is allowed
colors[red] = 255;
let redVal = colors[red];
//  ^?

colors[blue] = "da ba dee";
```

Similarly, we can write an index signature with template string pattern type.
One use of this might be to exempt properties starting with `data-` from TypeScript's excess property checking.
When we pass an object literal to something with an expected type, TypeScript will look for excess properties that weren't declared in the expected type.

```ts
// @errors: 2322 2375
interface Options {
    width?: number;
    height?: number;
}

let a: Options = {
    width: 100,
    height: 100,

    "data-blah": true,
};

interface OptionsWithDataProps extends Options {
    // Permit any property starting with 'data-'.
    [optName: `data-${string}`]: unknown;
}

let b: OptionsWithDataProps = {
    width: 100,
    height: 100,
    "data-blah": true,

    // Fails for a property which is not known, nor
    // starts with 'data-'
    "unknown-property": true,
};
```

A final note on index signatures is that they now permit union types, as long as they're a union of infinite-domain primitive types - specifically:

- `string`
- `number`
- `symbol`
- template string patterns (e.g. `` `hello-${string}` ``)

An index signature whose argument is a union of these types will de-sugar into several different index signatures.

```ts
interface Data {
  [optName: string | symbol]: any;
}

// Equivalent to

interface Data {
  [optName: string]: any;
  [optName: symbol]: any;
}
```

For more details, [read up on the pull request](https://github.com/microsoft/TypeScript/pull/44512)

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 4.4.html. Licence: CC BY 4.0, code MIT.
