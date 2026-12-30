# Disallowed Nullish and Truthy Checks

Maybe you've written a regex and forgotten to call `.test(...)` on it:

```ts
if (/0x[0-9a-f]/) {
    // Oops! This block always runs.
    // ...
}
```

or maybe you've accidentally written `=>` (which creates an arrow function) instead of `>=` (the greater-than-or-equal-to operator):

```ts
if (x => 0) {
    // Oops! This block always runs.
    // ...
}
```

or maybe you've tried to use a default value with `??`, but mixed up the precedence of `??` and a comparison operator like `<`:

```ts
function isValid(value: string | number, options: any, strictness: "strict" | "loose") {
    if (strictness === "loose") {
        value = +value
    }
    return value < options.max ?? 100;
    // Oops! This is parsed as (value < options.max) ?? 100
}

```

or maybe you've misplaced a parenthesis in a complex expression:

```ts
if (
    isValid(primaryValue, "strict") || isValid(secondaryValue, "strict") ||
    isValid(primaryValue, "loose" || isValid(secondaryValue, "loose"))
) {
    //                           ^^^^ 👀 Did we forget a closing ')'?
}
```

None of these examples do what the author intended, but they're all valid JavaScript code.
Previously TypeScript also quietly accepted these examples.

But with a little bit of experimentation, we found that many *many* bugs could be caught from flagging down suspicious examples like above.
In TypeScript 5.6, the compiler now errors when it can syntactically determine a truthy or nullish check will always evaluate in a specific way.
So in the above examples, you'll start to see errors:

```ts
if (/0x[0-9a-f]/) {
//  ~~~~~~~~~~~~
// error: This kind of expression is always truthy.
}

if (x => 0) {
//  ~~~~~~
// error: This kind of expression is always truthy.
}

function isValid(value: string | number, options: any, strictness: "strict" | "loose") {
    if (strictness === "loose") {
        value = +value
    }
    return value < options.max ?? 100;
    //     ~~~~~~~~~~~~~~~~~~~
    // error: Right operand of ?? is unreachable because the left operand is never nullish.
}

if (
    isValid(primaryValue, "strict") || isValid(secondaryValue, "strict") ||
    isValid(primaryValue, "loose" || isValid(secondaryValue, "loose"))
) {
    //                    ~~~~~~~
    // error: This kind of expression is always truthy.
}
```

Similar results can be achieved by enabling the ESLint `no-constant-binary-expression` rule, and you can [see some of the results they achieved in their blog post](https://eslint.org/blog/2022/07/interesting-bugs-caught-by-no-constant-binary-expression/);
but the new checks TypeScript performs does not have perfect overlap with the ESLint rule, and we also believe there is a lot of value in having these checks built into TypeScript itself.

Note that certain expressions are still allowed, even if they are always truthy or nullish.
Specifically, `true`, `false`, `0`, and `1` are all still allowed despite always being truthy or falsy, since code like the following:

```ts
while (true) {
    doStuff();

    if (something()) {
        break;
    }

    doOtherStuff();
}
```

is still idiomatic and useful, and code like the following:

```ts
if (true || inDebuggingOrDevelopmentEnvironment()) {
    // ...
}
```

is useful while iterating/debugging code.

If you're curious about the implementation or the sorts of bugs it catches, take a look at [the pull request that implemented this feature](https://github.com/microsoft/TypeScript/pull/59217).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.6.html. Licence: CC BY 4.0, code MIT.
