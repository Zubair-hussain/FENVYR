# Preserved Narrowing in Closures Following Last Assignments

TypeScript can usually figure out a more specific type for a variable based on checks that you might perform.
This process is called narrowing.

```ts
function uppercaseStrings(x: string | number) {
    if (typeof x === "string") {
        // TypeScript knows 'x' is a 'string' here.
        return x.toUpperCase();
    }
}
```

One common pain point was that these narrowed types weren't always preserved within function closures.

```ts
function getUrls(url: string | URL, names: string[]) {
    if (typeof url === "string") {
        url = new URL(url);
    }

    return names.map(name => {
        url.searchParams.set("name", name)
        //  ~~~~~~~~~~~~
        // error!
        // Property 'searchParams' does not exist on type 'string | URL'.

        return url.toString();
    });
}
```

Here, TypeScript decided that it wasn't "safe" to assume that `url` was *actually* a `URL` object in our callback function because it was mutated elsewhere;
however, in this instance, that arrow function is *always* created after that assignment to `url`, and it's also the *last* assignment to `url`.

TypeScript 5.4 takes advantage of this to make narrowing a little smarter.
When parameters and `let` variables are used in non-[hoisted](https://developer.mozilla.org/en-US/docs/Glossary/Hoisting) functions, the type-checker will look for a last assignment point.
If one is found, TypeScript can safely narrow from outside the containing function.
What that means is the above example just works now.

Note that narrowing analysis doesn't kick in if the variable is assigned anywhere in a nested function.
This is because there's no way to know for sure whether the function will be called later.

```ts
function printValueLater(value: string | undefined) {
    if (value === undefined) {
        value = "missing!";
    }

    setTimeout(() => {
        // Modifying 'value', even in a way that shouldn't affect
        // its type, will invalidate type refinements in closures.
        value = value;
    }, 500);

    setTimeout(() => {
        console.log(value.toUpperCase());
        //          ~~~~~
        // error! 'value' is possibly 'undefined'.
    }, 1000);
}
```

This should make lots of typical JavaScript code easier to express.
You can [read more about the change on GitHub](https://github.com/microsoft/TypeScript/pull/56908).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.4.html. Licence: CC BY 4.0, code MIT.
