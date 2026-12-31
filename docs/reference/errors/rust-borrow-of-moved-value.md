# Rust error: borrow of moved value

[Documentation](../README.md) · Rust errors

**A value was used after it was moved.**

## The message contains

```
borrow of moved value
```

## How to fix it

Assigning or passing a non-Copy value (String, Vec, Box) gives it away. Pass a reference (`&x`), call `.clone()` if you truly need two copies, or restructure so the last use does the move.

## The same advice applies to

- `E0382`
- `use of moved value`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
