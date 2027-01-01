# Python error: referenced before assignment

[Documentation](../README.md) · Python errors

**A local variable was read too early.**

## The message contains

```
referenced before assignment
```

## How to fix it

Assigning inside a function makes the name local. Pass it in, or use `nonlocal` or `global`.

## The same advice applies to

- `UnboundLocalError`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
