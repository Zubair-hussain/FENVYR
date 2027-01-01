# Rust error: also borrowed as immutable

[Documentation](../README.md) · Rust errors

**Read and write borrows overlap.**

## The message contains

```
also borrowed as immutable
```

## How to fix it

Copy out what you need first (`let n = v.len();`), then do the change. The borrow ends at its last use, so reordering lines is often enough.

## The same advice applies to

- `E0502`
- `also borrowed as mutable`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
