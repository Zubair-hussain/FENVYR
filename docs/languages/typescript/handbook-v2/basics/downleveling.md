# The Basics: Downleveling

One other difference from the above was that our nullish coalescing expression was rewritten from

```js
(date ?? new Date()).toDateString();
```

to

```js
(date !== null && date !== void 0 ? date : new Date()).toDateString();
```

Why did this happen?

Nullish coalescing (`??`) is a feature from ECMAScript 2020.
TypeScript has the ability to rewrite code from newer versions of ECMAScript to older ones such as ECMAScript 2015 (a.k.a. ES6).
This process of moving from a newer or "higher" version of ECMAScript down to an older or "lower" one is sometimes called _downleveling_.

Running with `--target es2015` changes TypeScript to target ECMAScript 2015, meaning code should be able to run wherever ECMAScript 2015 is supported.
By default, TypeScript targets the latest stable ECMAScript version, keeping modern JavaScript syntax intact.
So running `tsc hello.ts` (or `tsc --target es2020 hello.ts`) gives us the following output:

```js
function greet(person, date) {
  console.log(`Hello ${person}, today is ${(date ?? new Date()).toDateString()}!`);
}
greet("Maddison", new Date());
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/handbook-v2/Basics.html. Licence: CC BY 4.0, code MIT.
