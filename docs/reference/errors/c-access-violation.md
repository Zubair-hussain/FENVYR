# C error: access violation

[Documentation](../README.md) · C errors

**Memory was used that is not yours.**

## The message contains

```
access violation
```

## How to fix it

Usual causes: a NULL or freed pointer, an index past the end, or a pointer to a finished function's local. Build with `-g -fsanitize=address` to get the exact line.

## The same advice applies to

- `segmentation fault`
- `SIGSEGV`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
