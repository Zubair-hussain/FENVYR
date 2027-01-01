# C error: double free

[Documentation](../README.md) · C errors

**Memory was freed wrongly.**

## The message contains

```
double free
```

## How to fix it

Free each block once, then set the pointer to NULL. Only free what malloc returned.

## The same advice applies to

- `use-after-free`
- `free(): invalid pointer`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
