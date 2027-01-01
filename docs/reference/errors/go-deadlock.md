# Go error: deadlock

[Documentation](../README.md) · Go errors

**Every goroutine is waiting.**

## The message contains

```
deadlock
```

## How to fix it

A channel has no reader or writer. Close channels when done, receive in another goroutine, and match every `wg.Add` with `Done`.

## The same advice applies to

- `all goroutines are asleep`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
