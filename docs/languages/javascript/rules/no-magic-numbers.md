# no-magic-numbers

'Magic numbers' are numbers that occur multiple times in code without an explicit meaning.
They should preferably be replaced by named constants.

```js
const now = Date.now(),
    inOneHour = now + (60 * 60 * 1000);
```

---
Source: ESLint, https://eslint.org/docs/latest/rules/no-magic-numbers. Licence: MIT.
