# Preserved Narrowing in Closures Following Last Assignments: Object.groupBy and Map.groupBy

TypeScript 5.4 adds declarations for JavaScript's new `Object.groupBy` and `Map.groupBy` static methods.

`Object.groupBy` takes an iterable, and a function that decides which "group" each element should be placed in.
The function needs to make a "key" for each distinct group, and `Object.groupBy` uses that key to make an object where every key maps to an array with the original element in it.

So the following JavaScript:

```js
const array = [0, 1, 2, 3, 4, 5];

const myObj = Object.groupBy(array, (num, index) => {
    return num % 2 === 0 ? "even": "odd";
});
```

is basically equivalent to writing this:

```js
const myObj = {
    even: [0, 2, 4],
    odd: [1, 3, 5],
};
```

`Map.groupBy` is similar, but produces a `Map` instead of a plain object.
This might be more desirable if you need the guarantees of `Map`s, you're dealing with APIs that expect `Map`s, or you need to use any kind of key for grouping - not just keys that can be used as property names in JavaScript.

```js
const myObj = Map.groupBy(array, (num, index) => {
    return num % 2 === 0 ? "even" : "odd";
});
```

and just as before, you could have created `myObj` in an equivalent way:

```js
const myObj = new Map();

myObj.set("even", [0, 2, 4]);
myObj.set("odd", [1, 3, 5]);
```

Note that in the above example of `Object.groupBy`, the object produced uses all optional properties.

```ts
interface EvenOdds {
    even?: number[];
    odd?: number[];
}

const myObj: EvenOdds = Object.groupBy(...);

myObj.even;
//    ~~~~
// Error to access this under 'strictNullChecks'.
```

This is because there's no way to guarantee in a general way that *all* the keys were produced by `groupBy`.

Note also that these methods are only accessible by configuring your `target` to `esnext` or adjusting your `lib` settings.
We expect they will eventually be available under a stable `es2024` target.

We'd like to extend a thanks to [Kevin Gibbons](https://github.com/bakkot) for [adding the declarations to these `groupBy` methods](https://github.com/microsoft/TypeScript/pull/56805).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.4.html. Licence: CC BY 4.0, code MIT.
