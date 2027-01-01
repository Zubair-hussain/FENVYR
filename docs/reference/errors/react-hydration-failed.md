# React error: Hydration failed

[Documentation](../README.md) · React errors

**Server and browser HTML differ.**

## The message contains

```
Hydration failed
```

## How to fix it

Do not use dates, random values or `window` during the first render. Set them in `useEffect`.

## The same advice applies to

- `did not match`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
