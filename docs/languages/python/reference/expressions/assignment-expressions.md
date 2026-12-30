# Expressions: Assignment expressions

```python
assignment_expression: [`identifier` ":="] `expression`
```

An assignment expression (sometimes also called a "named expression" or
"walrus") assigns an `python-grammar:expression` to an
`python-grammar:identifier`, while also returning the value of the
`python-grammar:expression`.

One common use case is when handling matched regular expressions:

```python
if matching := pattern.search(data):
    do_something(matching)
```

Or, when processing a file stream in chunks:

```python
while chunk := file.read(9000):
    process(chunk)
```

Assignment expressions must be surrounded by parentheses when
used as expression statements and when used as sub-expressions in
slicing, conditional, lambda,
keyword-argument, and comprehension-if expressions and
in `assert`, `with`, and `assignment` statements.
In all other places where they can be used, parentheses are not required,
including in `if` and `while` statements.

New in version 3.8
   See `572` for more details about assignment expressions.

---
Source: Python documentation, https://docs.python.org/3/reference/expressions.html. Licence: PSF License 2, examples 0BSD.
