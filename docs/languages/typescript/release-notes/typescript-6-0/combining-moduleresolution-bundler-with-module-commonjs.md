# Less Context-Sensitivity on `this`-less Functions: Combining --moduleResolution bundler with --module commonjs

TypeScript's `--moduleResolution bundler` setting was previously only allowed to be used with `--module esnext` or `--module preserve`;
however, with the deprecation of `--moduleResolution node` (a.k.a. `--moduleResolution node10`), this new combination is often the most suitable upgrade path for many projects.

Projects will often want to instead plan out a migration towards either

* `--module preserve` and `--moduleResolution bundler`
* `--module nodenext`

depending on your project type (e.g. bundled web app, Bun app, or Node.js app).

More information can be found at [this implementing pull request](https://github.com/microsoft/TypeScript/pull/62320).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 6.0.html. Licence: CC BY 4.0, code MIT.
