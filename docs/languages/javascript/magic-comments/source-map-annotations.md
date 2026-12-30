# Magic comments: Source map annotations

Source map annotations associate JavaScript code with source files, making generated, evaluated, or minified code easier to debug.

They are specified in the TC39 specification [ECMA-426 Source map format](https://tc39.es/ecma426/).

### Source URLs

The following annotation gives a piece of code a URL identifier.

```js
//# sourceURL=<url>
```

The syntax and placement requirements are as follows:

- This comment be must placed at the _end_ of the script _after_ any code (other single-line comments, whitespace, and line terminators are allowed to follow it).
- The comment must be a line comment.
- The sigil may be a `@` instead of `#`, but `#` is preferred (`//@` might conflict with [Internet Explorer pragmas](#legacy_conditional_compilation)).
- There can be any amount of whitespace before and after `sourceURL=<url>`.
- The `<url>` must not contain whitespace characters (they should be percent-encoded as `%20`).

Source URLs are especially useful for code not originating from resources already associated with URLs, such as code executed with `eval()`:

```js
eval(
  'console.log("Hello"); throw new Error("error");\n//# sourceURL=generated-code.js',
);
```

The above may generate the following output in the browser console:

```plain
Hello        generated-code.js:1
Uncaught Error: error
    <anonymous> generated-code.js:1
    <anonymous> debugger eval code:1
```

This annotation is used by many features and is primarily associated with debugging:

- Console/debugger output, as demonstrated above.
- The `Error` `stack` property.
- Resolving the `sourceMapURL`.

See also [naming evaluated code with `sourceURL`](https://developer.chrome.com/docs/devtools/javascript/source-maps#sourceurl) on developer.chrome.com and [Give your eval a name with `//@ sourceURL`](https://web.archive.org/web/20120814122523/http://blog.getfirebug.com/2009/08/11/give-your-eval-a-name-with-sourceurl/) on Firebug.

### Source map URLs

The following annotation links generated code to a [source map](https://developer.mozilla.org/en-US/docs/Glossary/Source_map).

```js
//# sourceMappingURL=<url>
```

The syntax and placement requirements are the same as those of `sourceURL`.

The source map URL can be a relative URL, in which case it can be resolved to the `sourceURL`, the `<script>` element's `src` attribute, the `<script>` element's containing document's origin, etc., as defined in [ECMA 426](https://tc39.es/ecma426/#sec-linking-generated-code). It can also be a `data:` URL containing an inline source map. The HTTP `SourceMap` header takes precedence over this comment.

A debugger can use the map to display the original source and map breakpoints to a minified bundle. This is also useful in editors for go-to-definition, finding references, etc.

Build tools (bundlers, transpilers, etc.) generate this comment in the compiled output along with the map. Regular developers usually do not need to hand-write them.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Magic_comments. Licence: CC BY-SA 2.5, code examples CC0.
