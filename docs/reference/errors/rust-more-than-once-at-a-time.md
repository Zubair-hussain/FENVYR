# Rust error: more than once at a time

[Documentation](../README.md) · Rust errors

**Two mutable borrows at once.**

## The message contains

```
more than once at a time
```

## How to fix it

Only one `&mut` may be alive. End the first borrow before starting the second, split the data with `split_at_mut`, or borrow different fields directly.

## The same advice applies to

- `E0499`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
