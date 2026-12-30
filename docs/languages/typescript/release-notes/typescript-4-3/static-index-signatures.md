# Separate Write Types on Properties: static Index Signatures

Index signatures allow us to set more properties on a value than a type explicitly declares.

```ts
class Foo {
  hello = "hello";
  world = 1234;

  // This is an index signature:
  [propName: string]: string | number | undefined;
}

let instance = new Foo();

// Valid assignment
instance["whatever"] = 42;

// Has type 'string | number | undefined'.
let x = instance["something"];
```

Up until now, an index signature could only be declared on the instance side of a class.
Thanks to [a pull request](https://github.com/microsoft/TypeScript/pull/37797) from [Wenlu Wang](https://github.com/microsoft/TypeScript/pull/37797), index signatures can now be declared as `static`.

```ts
class Foo {
  static hello = "hello";
  static world = 1234;

  static [propName: string]: string | number | undefined;
}

// Valid.
Foo["whatever"] = 42;

// Has type 'string | number | undefined'
let x = Foo["something"];
```

The same sorts of rules apply for index signatures on the static side of a class as they do for the instance side - namely, that every other static property has to be compatible with the index signature.

```ts
class Foo {
  static prop = true;
  //     ~~~~
  // Error! Property 'prop' of type 'boolean'
  // is not assignable to string index type
  // 'string | number | undefined'.

  static [propName: string]: string | number | undefined;
}
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 4.3.html. Licence: CC BY 4.0, code MIT.
