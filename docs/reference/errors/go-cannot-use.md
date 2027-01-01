# Go error: cannot use

[Documentation](../README.md) · Go errors

**The type does not match.**

## The message contains

```
cannot use
```

## How to fix it

Convert explicitly, such as `int64(x)` or `strconv.Itoa(n)`. For interfaces, check that every method exists and whether it needs a pointer receiver.

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
