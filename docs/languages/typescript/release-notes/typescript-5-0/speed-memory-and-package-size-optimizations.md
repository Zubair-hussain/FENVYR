# Decorators: Speed, Memory, and Package Size Optimizations

TypeScript 5.0 contains lots of powerful changes across our code structure, our data structures, and algorithmic implementations.
What these all mean is that your entire experience should be faster - not just running TypeScript, but even installing it.

Here are a few interesting wins in speed and size that we've been able to capture relative to TypeScript 4.9.

Scenario | Time or Size Relative to TS 4.9
---------|--------------------
material-ui build time | 89%
TypeScript Compiler startup time | 89%
Playwright build time | 88%
TypeScript Compiler self-build time | 87%
Outlook Web build time | 82%
VS Code build time | 80%
typescript npm Package Size | 59%

![Chart of build/run times and package size of TypeScript 5.0 relative to TypeScript 4.9: material-ui docs build time: 89%; Playwright build time: 88%; tsc startup time: 87%; tsc build time: 87%; Outlook Web build time: 82%; VS Code build time: 80%; typescript Package Size: 59%](https://devblogs.microsoft.com/typescript/wp-content/uploads/sites/11/2023/03/speed-and-size-5-0-rc.png?1)

How?
There are a few notable improvements we'd like give more details on in the future.
But we won't make you wait for that blog post.

First off, we recently migrated TypeScript from namespaces to modules, allowing us to leverage modern build tooling that can perform optimizations like scope hoisting.
Using this tooling, revisiting our packaging strategy, and removing some deprecated code has shaved off about 26.4 MB from TypeScript 4.9's 63.8 MB package size.
It also brought us a notable speed-up through direct function calls.

TypeScript also added more uniformity to internal object types within the compiler, and also slimmed the data stored on some of these object types as well.
This reduced polymorphic and megamorphic use sites, while offsetting most of the necessary memory consumption that was necessary for uniform shapes.

We've also performed some caching when serializing information to strings.
Type display, which can happen as part of error reporting, declaration emit, code completions, and more, can end up being fairly expensive.
TypeScript now caches some commonly used machinery to reuse across these operations.

Another notable change we made that improved our parser was leveraging `var` to occasionally side-step the cost of using `let` and `const` across closures.
This improved some of our parsing performance.

Overall, we expect most codebases should see speed improvements from TypeScript 5.0, and have consistently been able to reproduce wins between 10% to 20%.
Of course this will depend on hardware and codebase characteristics, but we encourage you to try it out on your codebase today!

For more information, see some of our notable optimizations:

* [Migrate to Modules](https://github.com/microsoft/TypeScript/pull/51387)
* [`Node` Monomorphization](https://github.com/microsoft/TypeScript/pull/51682)
* [`Symbol` Monomorphization](https://github.com/microsoft/TypeScript/pull/51880)
* [`Identifier` Size Reduction](https://github.com/microsoft/TypeScript/pull/52170)
* [`Printer` Caching](https://github.com/microsoft/TypeScript/pull/52382)
* [Limited Usage of `var`](https://github.com/microsoft/TypeScript/issues/52924)

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.0.html. Licence: CC BY 4.0, code MIT.
