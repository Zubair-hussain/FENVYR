# Rust error: E0382

[Documentation](../README.md) · Rust errors

**A value was used after it was moved.**

## The message contains

```
E0382
```

## How to fix it

Assigning or passing a non-Copy value (String, Vec, Box) gives it away. Pass a reference (`&x`), call `.clone()` if you truly need two copies, or restructure so the last use does the move.

## The same advice applies to

- `use of moved value`
- `borrow of moved value`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
