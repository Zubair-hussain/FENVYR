# C error: stack smashing

[Documentation](../README.md) · C errors

**A write went past the end of an array.**

## The message contains

```
stack smashing
```

## How to fix it

Leave room for the final `\0`, and use sized calls such as snprintf.

## The same advice applies to

- `buffer overflow`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
