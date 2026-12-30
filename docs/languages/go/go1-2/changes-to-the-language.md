# Introduction to Go 1.2: Changes to the language

In the interest of firming up the specification, one corner case has been clarified,
with consequences for programs.
There is also one new language feature.

### Use of nil

The language now specifies that, for safety reasons,
certain uses of nil pointers are guaranteed to trigger a run-time panic.
For instance, in Go 1.0, given code like

	type T struct {
	    X [1<<24]byte
	    Field int32
	}

	func main() {
	    var x *T
	    ...
	}

the `nil` pointer `x` could be used to access memory incorrectly:
the expression `x.Field` could access memory at address `1<<24`.
To prevent such unsafe behavior, in Go 1.2 the compilers now guarantee that any indirection through
a nil pointer, such as illustrated here but also in nil pointers to arrays, nil interface values,
nil slices, and so on, will either panic or return a correct, safe non-nil value.
In short, any expression that explicitly or implicitly requires evaluation of a nil address is an error.
The implementation may inject extra tests into the compiled program to enforce this behavior.

Further details are in the
[design document](/s/go12nil).

_Updating_:
Most code that depended on the old behavior is erroneous and will fail when run.
Such programs will need to be updated by hand.

### Three-index slices

Go 1.2 adds the ability to specify the capacity as well as the length when using a slicing operation
on an existing array or slice.
A slicing operation creates a new slice by describing a contiguous section of an already-created array or slice:

	var array [10]int
	slice := array[2:4]

The capacity of the slice is the maximum number of elements that the slice may hold, even after reslicing;
it reflects the size of the underlying array.
In this example, the capacity of the `slice` variable is 8.

Go 1.2 adds new syntax to allow a slicing operation to specify the capacity as well as the length.
A second
colon introduces the capacity value, which must be less than or equal to the capacity of the
source slice or array, adjusted for the origin. For instance,

	slice = array[2:4:7]

sets the slice to have the same length as in the earlier example but its capacity is now only 5 elements (7-2).
It is impossible to use this new slice value to access the last three elements of the original array.

In this three-index notation, a missing first index (`[:i:j]`) defaults to zero but the other
two indices must always be specified explicitly.
It is possible that future releases of Go may introduce default values for these indices.

Further details are in the
[design document](/s/go12slice).

_Updating_:
This is a backwards-compatible change that affects no existing programs.

---
Source: The Go project, https://go.dev/doc/go1.2. Licence: BSD 3-Clause, text CC BY 4.0.
