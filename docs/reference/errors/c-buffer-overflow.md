# C error: buffer overflow

[Documentation](../README.md) · C errors

**A write went past the end of an array.**

## The message contains

```
buffer overflow
```

## How to fix it

Leave room for the final `\0`, and use sized calls such as snprintf.

## The same advice applies to

- `stack smashing`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
