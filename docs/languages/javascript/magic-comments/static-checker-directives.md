# Magic comments: Static checker directives

Static checkers and related development tools also interpret comments as configuration or metadata. Some examples include:

- **JSDoc**: [JSDoc annotations](https://www.typescriptlang.org/docs/handbook/jsdoc-supported-types.html) such as `@type` and `@param` supply type information. They also power editor features such as pop-up descriptions.
- **TypeScript (`tsc`)**: [`// @ts-check` and `// @ts-nocheck`](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-2-3.html#errors-in-js-files-with---checkjs) enable or disable type checking for a JavaScript file. `// @ts-ignore` suppresses diagnostics on the next line; [`// @ts-expect-error`](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-3-9.html#-ts-expect-error-comments) also reports an error if there was no error to suppress.
- **ESLint**: [Configuration comments](https://eslint.org/docs/latest/use/configure/rules) such as `/* eslint no-console: "warn" */` configure rules, while `// eslint-disable-next-line no-console` suppresses a rule for the next line.
- **Prettier**: [`// prettier-ignore`](https://prettier.io/docs/ignore#javascript) excludes the next syntax node from formatting.
- **Flow**: [`// @flow`](https://flow.org/en/docs/getting-started/) enables type checking for a file. [Comment types](https://flow.org/en/docs/types/comments/), such as `/*: number */`, embed type syntax inside JavaScript comments.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Magic_comments. Licence: CC BY-SA 2.5, code examples CC0.
