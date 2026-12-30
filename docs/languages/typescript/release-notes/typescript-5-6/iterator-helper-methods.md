# Disallowed Nullish and Truthy Checks: Iterator Helper Methods

JavaScript has a notion of *iterables* (things which we can iterate over by calling a `[Symbol.iterator]()` and getting an iterator) and *iterators* (things which have a `next()` method which we can call to try to get the next value as we iterate).
By and large, you don't typically have to think about these things when you toss them into a `for`/`of` loop, or `[...spread]` them into a new array.
But TypeScript does model these with the types `Iterable` and `Iterator` (and even `IterableIterator` which acts as both!), and these types describe the minimal set of members you need for constructs like `for`/`of` to work on them.

`Iterable`s (and `IterableIterator`s) are nice because they can be used in all sorts of places in JavaScript - but a lot of people found themselves missing methods on `Array`s like `map`, `filter`, and for some reason `reduce`.
That's why [a recent proposal was brought forward in ECMAScript](https://github.com/tc39/proposal-iterator-helpers) to add many methods (and more) from `Array` onto most of the `IterableIterator`s that are produced in JavaScript.

For example, every generator now produces an object that also has a `map` method and a `take` method.

```ts
function* positiveIntegers() {
    let i = 1;
    while (true) {
        yield i;
        i++;
    }
}

const evenNumbers = positiveIntegers().map(x => x * 2);

// Output:
//    2
//    4
//    6
//    8
//   10
for (const value of evenNumbers.take(5)) {
    console.log(value);
}
```

The same is true for methods like `keys()`, `values()`, and `entries()` on `Map`s and `Set`s.

```ts
function invertKeysAndValues<K, V>(map: Map<K, V>): Map<V, K> {
    return new Map(
        map.entries().map(([k, v]) => [v, k])
    );
}
```

You can also extend the new `Iterator` object:

```ts
/**
 * Provides an endless stream of `0`s.
 */
class Zeroes extends Iterator<number> {
    next() {
        return { value: 0, done: false } as const;
    }
}

const zeroes = new Zeroes();

// Transform into an endless stream of `1`s.
const ones = zeroes.map(x => x + 1);
```

And you can adapt any existing `Iterable`s or `Iterator`s into this new type with `Iterator.from`:

```ts
Iterator.from(...).filter(someFunction);
```

Now, we have to talk about naming.

Earlier we mentioned that TypeScript has types for `Iterable` and `Iterator`;
however, like we mentioned, these act sort of like "protocols" to ensure certain operations work.
*That means that not every value that is declared `Iterable` or `Iterator` in TypeScript will have those methods we mentioned above.*

But there is still a new **runtime value** called `Iterator`.
You can reference `Iterator`, as well as `Iterator.prototype`, as actual values in JavaScript.
This is a bit awkward since TypeScript already defines its own thing called `Iterator` purely for type-checking.
So due to this unfortunate name clash, TypeScript needs to introduce a separate type to describe these native/built-in iterable iterators.

TypeScript 5.6 introduces a new type called `IteratorObject`.
It is defined as follows:

```ts
interface IteratorObject<T, TReturn = unknown, TNext = unknown> extends Iterator<T, TReturn, TNext> {
    [Symbol.iterator](): IteratorObject<T, TReturn, TNext>;
}
```

Lots of built-in collections and methods produce subtypes of `IteratorObject`s (like `ArrayIterator`, `SetIterator`, `MapIterator`, and more), and both the core JavaScript and DOM types in `lib.d.ts`, along with `@types/node`, have been updated to use this new type.

Similarly, there is a `AsyncIteratorObject` type for parity.
`AsyncIterator` does not yet exist as a runtime value in JavaScript that brings the same methods for `AsyncIterable`s, [but it is an active proposal](https://github.com/tc39/proposal-async-iterator-helpers) and this new type prepares for it.

We'd like to thank [Kevin Gibbons](https://github.com/bakkot) who contributed [the changes for these types](https://github.com/microsoft/TypeScript/pull/58222), and who is one of the co-authors of [the proposal](https://github.com/tc39/proposal-iterator-helpers).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.6.html. Licence: CC BY 4.0, code MIT.
