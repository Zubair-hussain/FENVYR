# Preserved Narrowing in Closures Following Last Assignments: The NoInfer Utility Type

When calling generic functions, TypeScript is able to infer type arguments from whatever you pass in.

```ts
function doSomething<T>(arg: T) {
    // ...
}

// We can explicitly say that 'T' should be 'string'.
doSomething<string>("hello!");

// We can also just let the type of 'T' get inferred.
doSomething("hello!");
```

One challenge, however, is that it is not always clear what the "best" type is to infer.
This might lead to TypeScript rejecting valid calls, accepting questionable calls, or just reporting worse error messages when it catches a bug.

For example, let's imagine a `createStreetLight` function that takes a list of color names, along with an optional default color.

```ts
function createStreetLight<C extends string>(colors: C[], defaultColor?: C) {
    // ...
}

createStreetLight(["red", "yellow", "green"], "red");
```

What happens when we pass in a `defaultColor` that wasn't in the original `colors` array?
In this function, `colors` is supposed to be the "source of truth" and describe what can be passed to `defaultColor`.

```ts
// Oops! This is undesirable, but is allowed!
createStreetLight(["red", "yellow", "green"], "blue");
```

In this call, type inference decided that `"blue"` was just as valid of a type as `"red"` or `"yellow"` or `"green"`.
So instead of rejecting the call, TypeScript infers the type of `C` as `"red" | "yellow" | "green" | "blue"`.
You might say that inference just blue up in our faces!

One way people currently deal with this is to add a separate type parameter that's bounded by the existing type parameter.

```ts
function createStreetLight<C extends string, D extends C>(colors: C[], defaultColor?: D) {
}

createStreetLight(["red", "yellow", "green"], "blue");
//                                            ~~~~~~
// error!
// Argument of type '"blue"' is not assignable to parameter of type '"red" | "yellow" | "green" | undefined'.
```

This works, but is a little bit awkward because `D` probably won't be used anywhere else in the signature for `createStreetLight`.
While not bad *in this case*, using a type parameter only once in a signature is often a code smell.

That's why TypeScript 5.4 introduces a new `NoInfer<T>` utility type.
Surrounding a type in `NoInfer<...>` gives a signal to TypeScript not to dig in and match against the inner types to find candidates for type inference.

Using `NoInfer`, we can rewrite `createStreetLight` as something like this:

```ts
function createStreetLight<C extends string>(colors: C[], defaultColor?: NoInfer<C>) {
    // ...
}

createStreetLight(["red", "yellow", "green"], "blue");
//                                            ~~~~~~
// error!
// Argument of type '"blue"' is not assignable to parameter of type '"red" | "yellow" | "green" | undefined'.
```

Excluding the type of `defaultColor` from being explored for inference means that `"blue"` never ends up as an inference candidate, and the type-checker can reject it.

You can see the specific changes in [the implementing pull request](https://github.com/microsoft/TypeScript/pull/56794), along with [the initial implementation](https://github.com/microsoft/TypeScript/pull/52968) provided thanks to [Mateusz Burzyński](https://github.com/Andarist)!

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.4.html. Licence: CC BY 4.0, code MIT.
