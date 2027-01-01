# Rust error: behind a shared reference

[Documentation](../README.md) · Rust errors

**Cannot take a value out through a reference.**

## The message contains

```
behind a shared reference
```

## How to fix it

Use `.clone()`, `.as_ref()`, `Option::take`, or `std::mem::take` on a mutable reference.

## The same advice applies to

- `E0507`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
