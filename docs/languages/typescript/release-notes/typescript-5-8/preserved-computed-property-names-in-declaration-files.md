# Granular Checks for Branches in Return Expressions: Preserved Computed Property Names in Declaration Files

In an effort to make computed properties have more predictable emit in declaration files, TypeScript 5.8 will consistently preserve entity names (`bareVariables` and `dotted.names.that.look.like.this`) in computed property names in classes.

For example, consider the following code:

```ts
export let propName = "theAnswer";

export class MyClass {
    [propName] = 42;
//  ~~~~~~~~~~
// error!
// A computed property name in a class property declaration must have a simple literal type or a 'unique symbol' type.
}
```

Previous versions of TypeScript would issue an error when generating a declaration file for this module, and a best-effort declaration file would generate an index signature.

```ts
export declare let propName: string;
export declare class MyClass {
    [x: string]: number;
}
```

In TypeScript 5.8, the example code is now allowed, and the emitted declaration file will match what you wrote:

```ts
export declare let propName: string;
export declare class MyClass {
    [propName]: number;
}
```

Note that this does not create statically-named properties on the class.
You'll still end up with what is effectively an index signature like `[x: string]: number`, so for that use case, you'd need to use `unique symbol`s or literal types.

Note that writing this code was and currently is an error under the `--isolatedDeclarations` flag;
but we expect that thanks to this change, computed property names will generally be permitted in declaration emit.

Note that it's possible (though unlikely) that a file compiled in TypeScript 5.8 may generate a declaration file that is not backward compatible in TypeScript 5.7 or earlier.

For more information, [see the implementing PR](https://github.com/microsoft/TypeScript/pull/60052).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.8.html. Licence: CC BY 4.0, code MIT.
