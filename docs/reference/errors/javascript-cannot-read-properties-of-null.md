# JavaScript error: Cannot read properties of null

[Documentation](../README.md) · JavaScript errors

**A value was undefined.**

## The message contains

```
Cannot read properties of null
```

## How to fix it

The thing before the dot is missing. Use `a?.b`, give a default, or wait for the data to load. In React, start state as `[]` and not empty if you call `.map`.

## The same advice applies to

- `Cannot read properties of undefined`
- `is undefined`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
