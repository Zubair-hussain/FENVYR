# The Basics: Erased Types

Let's take a look at what happens when we compile the above function `greet` with `tsc --target es2015` to output JavaScript:

```ts
// @showEmit
// @target: es2015
function greet(person: string, date?: Date) {
  console.log(`Hello ${person}, today is ${(date ?? new Date()).toDateString()}!`);
}

greet("Maddison", new Date());
```

Notice two things here:

1. Our `person` and `date` parameters no longer have type annotations.
2. Our `date ?? new Date()` expression was converted to a longer conditional check (`date !== null && date !== void 0 ? date : new Date()`).

More on that second point later, but let's now focus on that first point.
Type annotations aren't part of JavaScript (or ECMAScript to be pedantic), so there really aren't any browsers or other runtimes that can just run TypeScript unmodified.
That's why TypeScript needs a compiler in the first place - it needs some way to strip out or transform any TypeScript-specific code so that you can run it.
Most TypeScript-specific code gets erased away, and likewise, here our type annotations were completely erased.

> **Remember**: Type annotations never change the runtime behavior of your program.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/handbook-v2/Basics.html. Licence: CC BY 4.0, code MIT.
