# React error: Maximum update depth exceeded

[Documentation](../README.md) · React errors

**An effect triggers itself.**

## The message contains

```
Maximum update depth exceeded
```

## How to fix it

The effect changes something in its own dependency list. Remove that dependency, or use the function form `set(x => x + 1)`.

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
