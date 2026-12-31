# Rust error: index out of bounds

[Documentation](../README.md) · Rust errors

**Index past the end.**

## The message contains

```
index out of bounds
```

## How to fix it

Use `.get(i)`, which returns an Option, and check loop bounds: `0..v.len()`, not `0..=v.len()`.

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
