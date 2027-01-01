# Rust error: E0507

[Documentation](../README.md) · Rust errors

**Cannot take a value out through a reference.**

## The message contains

```
E0507
```

## How to fix it

Use `.clone()`, `.as_ref()`, `Option::take`, or `std::mem::take` on a mutable reference.

## The same advice applies to

- `behind a shared reference`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
