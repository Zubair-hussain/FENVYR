# space-unary-word-ops

Requires spaces after unary word operators.

This rule was removed in ESLint v0.10.0 and replaced by the [space-unary-ops](space-unary-ops) rule.

## Rule Details

Examples of **incorrect** code for this rule:

```js
typeof!a
```

```js
void{a:0}
```

```js
new[a][0]
```

```js
delete(a.b)
```

Examples of **correct** code for this rule:

```js
delete a.b
```

```js
new C
```

```js
void 0
```

---
Source: ESLint, https://eslint.org/docs/latest/rules/space-unary-word-ops. Licence: MIT.
