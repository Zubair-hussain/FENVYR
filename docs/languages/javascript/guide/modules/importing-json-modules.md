# JavaScript modules: Importing JSON modules

We have seen how to import from JavaScript modules, where data is exported with `export` statements. You can also import values from modules written in other languages, as long as the runtime environment knows how to interpret them. The specification only defines two other resource types: JSON modules and [text modules](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import/with#text_modules_type_text). Here, we look at JSON modules, which are more common.

A JSON module is basically a standalone JSON file. When imported, it provides a single default export containing the parsed JSON value. You import it like this:

```js
import data from "./data.json" with { type: "json" };
```

Notice the extra `with { type: "json" }` at the end. This is an [import attribute](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import/with) that tells the runtime environment to validate that the loaded file is indeed JSON. We will talk more about them in the [Using modules on the web](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules/Modules_on_the_web#loading_non-javascript_resources) guide, because their semantics are not defined in the core language. You might be able to import JSON modules without `with { type: "json" }`. The only requirement is that if `with { type: "json" }` is specified, then the loaded module must be parsed as JSON. It is good practice to always declare the type of the module you are importing so it can work everywhere.

Text modules work similarly and result in strings.

```js
import text from "./text.txt" with { type: "text" };
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Modules. Licence: CC BY-SA 2.5, code examples CC0.
