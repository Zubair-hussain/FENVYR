# TypeScript for the New Programmer: TypeScript: A Static Type Checker

We said earlier that some languages wouldn't allow those buggy programs to run at all.
Detecting errors in code without running it is referred to as _static checking_.
Determining what's an error and what's not based on the kinds of values being operated on is known as static _type_ checking.

TypeScript checks a program for errors before execution, and does so based on the _kinds of values_, making it a _static type checker_.
For example, the last example above has an error because of the _type_ of `obj`.
Here's the error TypeScript found:

```ts
// @errors: 2551
const obj = { width: 10, height: 15 };
const area = obj.width * obj.heigth;
```

### A Typed Superset of JavaScript

How does TypeScript relate to JavaScript, though?

#### Syntax

TypeScript is a language that is a _superset_ of JavaScript: JS syntax is therefore legal TS.
Syntax refers to the way we write text to form a program.
For example, this code has a _syntax_ error because it's missing a `)`:

```ts
// @errors: 1005
let a = (4
```

TypeScript doesn't consider any JavaScript code to be an error because of its syntax.
This means you can take any working JavaScript code and put it in a TypeScript file without worrying about exactly how it is written.

#### Types

However, TypeScript is a _typed_ superset, meaning that it adds rules about how different kinds of values can be used.
The earlier error about `obj.heigth` was not a _syntax_ error: it is an error of using some kind of value (a _type_) in an incorrect way.

As another example, this is JavaScript code that you can run in your browser, and it _will_ log a value:

```js
console.log(4 / []);
```

This syntactically-legal program logs `Infinity`.
TypeScript, though, considers division of number by an array to be a nonsensical operation, and will issue an error:

```ts
// @errors: 2363
console.log(4 / []);
```

It's possible you really _did_ intend to divide a number by an array, perhaps just to see what happens, but most of the time, though, this is a programming mistake.
TypeScript's type checker is designed to allow correct programs through while still catching as many common errors as possible.
(Later, we'll learn about settings you can use to configure how strictly TypeScript checks your code.)

If you move some code from a JavaScript file to a TypeScript file, you might see _type errors_ depending on how the code is written.
These may be legitimate problems with the code, or TypeScript being overly conservative.
Throughout this guide we'll demonstrate how to add various TypeScript syntax to eliminate such errors.

#### Runtime Behavior

TypeScript is also a programming language that preserves the _runtime behavior_ of JavaScript.
For example, dividing by zero in JavaScript produces `Infinity` instead of throwing a runtime exception.
As a principle, TypeScript **never** changes the runtime behavior of JavaScript code.

This means that if you move code from JavaScript to TypeScript, it is **guaranteed** to run the same way, even if TypeScript thinks that the code has type errors.

Keeping the same runtime behavior as JavaScript is a foundational promise of TypeScript because it means you can easily transition between the two languages without worrying about subtle differences that might make your program stop working.

#### Erased Types

Roughly speaking, once TypeScript's compiler is done with checking your code, it _erases_ the types to produce the resulting "compiled" code.
This means that once your code is compiled, the resulting plain JS code has no type information.

This also means that TypeScript never changes the _behavior_ of your program based on the types it inferred.
The bottom line is that while you might see type errors during compilation, the type system itself has no bearing on how your program works when it runs.

Finally, TypeScript doesn't provide any additional runtime libraries.
Your programs will use the same standard library (or external libraries) as JavaScript programs, so there's no additional TypeScript-specific framework to learn.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/get-started/TS for the New Programmer.html. Licence: CC BY 4.0, code MIT.
