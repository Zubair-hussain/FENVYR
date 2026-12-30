# Expressions: Lambdas

```python
lambda_expr: "lambda" [`parameter_list`] ":" `expression`
```

Lambda expressions (sometimes called lambda forms) are used to create anonymous
functions. The expression `lambda parameters: expression` yields a function
object.  The unnamed object behaves like a function object defined with:

```none
def <lambda>(parameters):
    return expression
```

See section `function` for the syntax of parameter lists.  Note that
functions created with lambda expressions cannot contain statements or
annotations.

---
Source: Python documentation, https://docs.python.org/3/reference/expressions.html. Licence: PSF License 2, examples 0BSD.
