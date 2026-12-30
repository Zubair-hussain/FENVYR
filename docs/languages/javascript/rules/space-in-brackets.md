# space-in-brackets

Enforces consistent spacing inside braces of object literals and brackets of array literals.

This rule was removed in ESLint v1.0.0 and replaced by the [object-curly-spacing](object-curly-spacing) and [array-bracket-spacing](array-bracket-spacing) rules.

While formatting preferences are very personal, a number of style guides require or disallow spaces between brackets:

```js
var obj = { foo: 'bar' };
var arr = [ 'foo', 'bar' ];
foo[ 'bar' ];

var obj = {foo: 'bar'};
var arr = ['foo', 'bar'];
foo['bar'];
```

---
Source: ESLint, https://eslint.org/docs/latest/rules/space-in-brackets. Licence: MIT.
