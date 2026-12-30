# Coverage profiling support for integration tests: Creating coverage profile reports

This section discusses how to use "`go tool covdata`" to produce human-readable reports from coverage data files.

### Reporting percent statements covered

To report a "percent statements covered" metric for each instrumented package, use the command "`go tool covdata percent -i=`".
Using the example from the [running](#running) section above:

```
$ ls somedata
covcounters.c6de772f99010ef5925877a7b05db4cc.2424989.1670252383678349347
covmeta.c6de772f99010ef5925877a7b05db4cc
$ go tool covdata percent -i=somedata
	main	coverage: 100.0% of statements
	mydomain.com/greetings	coverage: 100.0% of statements
$
```

The "statements covered" percentages here correspond directly to those reported by `go test -cover`.

---
Source: The Go project, https://go.dev/doc/build-cover. Licence: BSD 3-Clause, text CC BY 4.0.
