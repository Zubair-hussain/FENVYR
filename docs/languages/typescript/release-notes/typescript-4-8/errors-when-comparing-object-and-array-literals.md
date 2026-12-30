# Improved Intersection Reduction, Union Compatibility, and Narrowing: Errors When Comparing Object and Array Literals

In many languages, operators like `==` perform what's called "value" equality on objects.
For example, in Python it's valid to check whether a list is empty by checking whether a value is equal to the empty list using `==`.

```py
if people_at_home == []:
    print("here's where I lie, broken inside. </3")
    adopt_animals()
```

This is not the case in JavaScript, where `==` and `===` between objects (and therefore, arrays) check whether both references point to the same value.
We believe that similar code in JavaScript is at best an early foot-gun for JavaScript developers, and at worst a bug in production code.
That's why TypeScript now disallows code like the following.

```ts
if (peopleAtHome === []) {
//  ~~~~~~~~~~~~~~~~~~~
// This condition will always return 'false' since JavaScript compares objects by reference, not value.
    console.log("here's where I lie, broken inside. </3")
    adoptAnimals();
}
```

We'd like to extend our gratitude to [Jack Works](https://github.com/Jack-Works) who contributed this check.
You can [view the changes involved here](https://github.com/microsoft/TypeScript/pull/45978).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 4.8.html. Licence: CC BY 4.0, code MIT.
