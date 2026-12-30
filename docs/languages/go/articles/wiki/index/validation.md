# Introduction: Validation

As you may have observed, this program has a serious security flaw: a user
can supply an arbitrary path to be read/written on the server. To mitigate
this, we can write a function to validate the title with a regular expression.

First, add `"regexp"` to the `import` list.
Then we can create a global variable to store our validation
expression:

{{code "final-noclosure.go" `/^var validPath/`}}

The function `regexp.MustCompile` will parse and compile the
regular expression, and return a `regexp.Regexp`.
`MustCompile` is distinct from `Compile` in that it will
panic if the expression compilation fails, while `Compile` returns
an `error` as a second parameter.

Now, let's write a function that uses the `validPath`
expression to validate path and extract the page title:

{{code "final-noclosure.go" `/func getTitle/` `/^}/`}}

If the title is valid, it will be returned along with a `nil`
error value. If the title is invalid, the function will write a
"404 Not Found" error to the HTTP connection, and return an error to the
handler. To create a new error, we have to import the `errors`
package.

Let's put a call to `getTitle` in each of the handlers:

{{code "final-noclosure.go" `/^func viewHandler/` `/^}/`}}
{{code "final-noclosure.go" `/^func editHandler/` `/^}/`}}
{{code "final-noclosure.go" `/^func saveHandler/` `/^}/`}}

---
Source: The Go project, https://go.dev/doc/articles/wiki/index. Licence: BSD 3-Clause, text CC BY 4.0.
