# Expressions: Conditional expressions

```python
conditional_expression: `or_test` ["if" `or_test` "else" `expression`]
expression: `conditional_expression` | `lambda_expr`
```

A conditional expression (sometimes called a "ternary operator") is an
alternative to the if-else statement. As it is an expression, it returns a value
and can appear as a sub-expression.

The expression `x if C else y` first evaluates the condition, *C* rather than *x*.
If *C* is true, *x* is evaluated and its value is returned; otherwise, *y* is
evaluated and its value is returned.

Conditional expressions group from right to left, so
`a if b else c if d else e` means `a if b else (c if d else e)`:

```python
>>> n = 2
>>> print('positive' if n > 0
...       else 'negative' if n < 0
...       else 'zero')
positive
```

See `308` for more details about conditional expressions.

---
Source: Python documentation, https://docs.python.org/3/reference/expressions.html. Licence: PSF License 2, examples 0BSD.
