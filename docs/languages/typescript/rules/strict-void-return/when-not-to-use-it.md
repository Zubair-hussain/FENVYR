# strict void return: When Not To Use It

Some projects are architected so that values returned from synchronous `void` functions are generally safe.
If you only want to check for misused `void`s with asynchronous functions then you can use [`no-misused-promises`](./no-misused-promises.mdx) instead.

In browser contexts, an unhandled Promise will be reported as an error in the console.
It's generally a good idea to also show some kind of indicator on the page that something went wrong,
but if you are just prototyping or don't care about that, the default behavior might be acceptable.
In such cases you can disable this rule.

Similarly, the default server runtime behaviors of crashing the process on unhandled Promise rejections
might be acceptable when developing, for example, a CLI tool.
If your promise handlers simply call `process.exit(1)` on rejection,
you may prefer to avoid this rule and rely on the default behavior.

---
Source: typescript-eslint, https://typescript-eslint.io/rules/strict-void-return. Licence: MIT.
