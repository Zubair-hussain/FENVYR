# C error: free(): invalid pointer

[Documentation](../README.md) · C errors

**Memory was freed wrongly.**

## The message contains

```
free(): invalid pointer
```

## How to fix it

Free each block once, then set the pointer to NULL. Only free what malloc returned.

## The same advice applies to

- `double free`
- `use-after-free`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
