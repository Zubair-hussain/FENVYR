# Rust error: may outlive the current function

[Documentation](../README.md) · Rust errors

**A closure borrows something that may be gone.**

## The message contains

```
may outlive the current function
```

## How to fix it

Add `move` before the closure. Clone first if you still need the value.

## The same advice applies to

- `E0373`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
