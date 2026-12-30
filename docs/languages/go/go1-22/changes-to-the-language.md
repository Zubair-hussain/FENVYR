# Introduction to Go 1.22: Changes to the language

Go 1.22 makes two changes to "for" loops.

  - Previously, the variables declared by a "for" loop were created once and updated by each iteration. In Go 1.22, each iteration of the loop creates new variables, to avoid accidental sharing bugs.
    The [transition support tooling](/wiki/LoopvarExperiment#my-test-fails-with-the-change-how-can-i-debug-it)
    described in the proposal continues to work in the same way it did in Go 1.21.
  - "For" loops may now range over integers.
    For [example](/play/p/ky02zZxgk_r?v=gotip):

    	package main

    	import "fmt"

    	func main() {
    	  for i := range 10 {
    	    fmt.Println(10 - i)
    	  }
    	  fmt.Println("go1.22 has lift-off!")
    	}

    See the spec for [details](/ref/spec#For_range).

Go 1.22 includes a preview of a language change we are considering
for a future version of Go: [range-over-function iterators](/wiki/RangefuncExperiment).
Building with `GOEXPERIMENT=rangefunc` enables this feature.

---
Source: The Go project, https://go.dev/doc/go1.22. Licence: BSD 3-Clause, text CC BY 4.0.
