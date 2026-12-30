# Introduction to Go 1.4: Changes to the language

### For-range loops

Up until Go 1.3, `for`-`range` loop had two forms

	for i, v := range x {
		...
	}

and

	for i := range x {
		...
	}

If one was not interested in the loop values, only the iteration itself, it was still
necessary to mention a variable (probably the [blank identifier](/ref/spec#Blank_identifier), as in
`for` `_` `=` `range` `x`), because
the form

	for range x {
		...
	}

was not syntactically permitted.

This situation seemed awkward, so as of Go 1.4 the variable-free form is now legal.
The pattern arises rarely but the code can be cleaner when it does.

_Updating_: The change is strictly backwards compatible to existing Go
programs, but tools that analyze Go parse trees may need to be modified to accept
this new form as the
`Key` field of [`RangeStmt`](/pkg/go/ast/#RangeStmt)
may now be `nil`.

### Method calls on \*\*T

Given these declarations,

	type T int
	func (T) M() {}
	var x **T

both `gc` and `gccgo` accepted the method call

	x.M()

which is a double dereference of the pointer-to-pointer `x`.
The Go specification allows a single dereference to be inserted automatically,
but not two, so this call is erroneous according to the language definition.
It has therefore been disallowed in Go 1.4, which is a breaking change,
although very few programs will be affected.

_Updating_: Code that depends on the old, erroneous behavior will no longer
compile but is easy to fix by adding an explicit dereference.

---
Source: The Go project, https://go.dev/doc/go1.4. Licence: BSD 3-Clause, text CC BY 4.0.
