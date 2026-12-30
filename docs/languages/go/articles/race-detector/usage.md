# Introduction: Usage

To help diagnose such bugs, Go includes a built-in data race detector.
To use it, add the `-race` flag to the go command:

```go
$ go test -race mypkg    // to test the package
$ go run -race mysrc.go  // to run the source file
$ go build -race mycmd   // to build the command
$ go install -race mypkg // to install the package
```

---
Source: The Go project, https://go.dev/doc/articles/race_detector. Licence: BSD 3-Clause, text CC BY 4.0.
