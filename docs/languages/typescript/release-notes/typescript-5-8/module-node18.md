# Granular Checks for Branches in Return Expressions: --module node18

TypeScript 5.8 introduces a stable `--module node18` flag.
For users who are fixed on using Node.js 18, this flag provides a stable point of reference that does not incorporate certain behaviors that are in `--module nodenext`.
Specifically:

* `require()` of ECMAScript modules is disallowed under `node18`, but allowed under `nodenext`
* import assertions (deprecated in favor of import attributes) are allowed under `node18`, but are disallowed under `nodenext`

See more at both [the `--module node18` pull request](https://github.com/microsoft/TypeScript/pull/60722) and [changes made to `--module nodenext`](https://github.com/microsoft/TypeScript/pull/60761).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.8.html. Licence: CC BY 4.0, code MIT.
