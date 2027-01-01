# Go error: concurrent map

[Documentation](../README.md) · Go errors

**A map is used by several goroutines.**

## The message contains

```
concurrent map
```

## How to fix it

Protect it with a `sync.Mutex` or use `sync.Map`. Run `go test -race`.

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
