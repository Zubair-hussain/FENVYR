# Rust error: attempt to subtract with overflow

[Documentation](../README.md) · Rust errors

**A number went out of range.**

## The message contains

```
attempt to subtract with overflow
```

## How to fix it

Unsigned numbers cannot go below zero. Use `checked_sub`, `saturating_sub`, or a signed type.

## The same advice applies to

- `attempt to add with overflow`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
