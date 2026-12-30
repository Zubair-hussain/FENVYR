# Disallowed Nullish and Truthy Checks: Granular Commit Characters

TypeScript's language service now provides its own *commit characters* for each completion item.
Commit characters are specific characters that, when typed, will automatically commit the currently-suggested completion item.

What this means is that over time your editor will now more frequently commit to the currently-suggested completion item when you type certain characters.
For example, take the following code:

```ts
declare let food: {
    eat(): any;
}

let f = (foo/**/
```

If our cursor is at `/**/`, it's unclear if the code we're writing is going to be something like `let f = (food.eat())` or `let f = (foo, bar) => foo + bar`.
You could imagine that the editor might be able to auto-complete differently depending on which character we type out next.
For instance, if we type in the period/dot character (`.`), we probably want the editor to complete with the variable `food`;
but if we type the comma character (`,`), we might be writing out a parameter in an arrow function.

Unfortunately, previously TypeScript just signaled to editors that the current text might define a new parameter name so that *no* commit characters were safe.
So hitting a `.` wouldn't do anything even if it was "obvious" that the editor should auto-complete with the word `food`.

TypeScript now explicitly lists which characters are safe to commit for each completion item.
While this won't *immediately* change your day-to-day experience, editors that support these commit characters should see behavioral improvements over time.
To see those improvements right now, you can now [use the TypeScript nightly extension](https://marketplace.visualstudio.com/items?itemName=ms-vscode.vscode-typescript-next) with [Visual Studio Code Insiders](https://code.visualstudio.com/insiders/).
Hitting `.` in the code above correctly auto-completes with `food`.

For more information, see [the pull request that added commit characters](https://github.com/microsoft/TypeScript/pull/59339) along with our [adjustments to commit characters depending on context](https://github.com/microsoft/TypeScript/pull/59523).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.6.html. Licence: CC BY 4.0, code MIT.
