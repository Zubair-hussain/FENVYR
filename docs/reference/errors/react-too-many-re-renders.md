# React error: Too many re-renders

[Documentation](../README.md) · React errors

**State is set while rendering.**

## The message contains

```
Too many re-renders
```

## How to fix it

Pass a function, `onClick={() => set(1)}`, not `onClick={set(1)}`. Move updates into an effect or handler.

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
