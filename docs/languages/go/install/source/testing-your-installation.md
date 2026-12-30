# Installing Go from source: Testing your installation

Check that Go is installed correctly by building a simple program.

Create a file named `hello.go` and put the following program in it:

```go
package main

import "fmt"

func main() {
	fmt.Printf("hello, world\n")
}
```

Then run it with the `go` tool:

```go
$ go run hello.go
hello, world
```

If you see the "hello, world" message then Go is installed correctly.

---
Source: The Go project, https://go.dev/doc/install/source. Licence: BSD 3-Clause, text CC BY 4.0.
