# Rust error: cannot assign twice to immutable

[Documentation](../README.md) · Rust errors

**The variable is not mutable.**

## The message contains

```
cannot assign twice to immutable
```

## How to fix it

Declare it with `let mut`, or take `&mut self` or `&mut T`.

## The same advice applies to

- `E0384`
- `E0596`
- `as mutable`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
