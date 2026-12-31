# Rust error: E0373

[Documentation](../README.md) · Rust errors

**A closure borrows something that may be gone.**

## The message contains

```
E0373
```

## How to fix it

Add `move` before the closure. Clone first if you still need the value.

## The same advice applies to

- `may outlive the current function`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
