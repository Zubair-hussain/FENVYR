# Rust error: E0499

[Documentation](../README.md) · Rust errors

**Two mutable borrows at once.**

## The message contains

```
E0499
```

## How to fix it

Only one `&mut` may be alive. End the first borrow before starting the second, split the data with `split_at_mut`, or borrow different fields directly.

## The same advice applies to

- `more than once at a time`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
