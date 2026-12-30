# The Basics: Strictness

Different users come to TypeScript looking for different things in a type-checker.
Some people are looking for a more loose experience which can help validate only some parts of their program, and still have decent tooling, where types are optional, inference takes lenient types, and there's no checking for potentially `null`/`undefined` values.
If you're migrating existing JavaScript, turning strict checks off can be a desirable first step.

In contrast, most users prefer to have TypeScript validate as much as it can straight away, and that's why TypeScript enables strictness settings by default.
These strictness settings turn static type-checking from a switch (either your code is checked or not) into something closer to a dial.
The further you turn this dial up, the more TypeScript will check for you.
This can require a little extra work, but generally speaking it pays for itself in the long run, and enables more thorough checks and more accurate tooling.
When possible, a new codebase should always keep these strictness checks on.

TypeScript has several type-checking strictness flags that can be turned on or off, and all of our examples will be written with all of them enabled unless otherwise stated.
The [`strict`](/tsconfig#strict) flag in the CLI, or `"strict": true` in a [`tsconfig.json`](https://www.typescriptlang.org/docs/handbook/tsconfig-json.html) (on by default) toggles them all on simultaneously, and we can opt out of them individually or set `"strict": false`.
The two biggest ones you should know about are [`noImplicitAny`](/tsconfig#noImplicitAny) and [`strictNullChecks`](/tsconfig#strictNullChecks).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/handbook-v2/Basics.html. Licence: CC BY 4.0, code MIT.
