# Introduction: Introducing Function Literals and Closures

Catching the error condition in each handler introduces a lot of repeated code.
What if we could wrap each of the handlers in a function that does this
validation and error checking? Go's
function
literals provide a powerful means of abstracting functionality
that can help us here.

First, we re-write the function definition of each of the handlers to accept
a title string:

```go
func viewHandler(w http.ResponseWriter, r *http.Request, title string)
func editHandler(w http.ResponseWriter, r *http.Request, title string)
func saveHandler(w http.ResponseWriter, r *http.Request, title string)
```

Now let's define a wrapper function that takes a function of the above
type, and returns a function of type `http.HandlerFunc`
(suitable to be passed to the function `http.HandleFunc`):

```go
func makeHandler(fn func (http.ResponseWriter, *http.Request, string)) http.HandlerFunc {
    return func(w http.ResponseWriter, r *http.Request) {
        // Here we will extract the page title from the Request,
        // and call the provided handler 'fn'
    }
}
```

The returned function is called a closure because it encloses values defined
outside of it. In this case, the variable `fn` (the single argument
to `makeHandler`) is enclosed by the closure. The variable
`fn` will be one of our save, edit, or view handlers.

Now we can take the code from `getTitle` and use it here
(with some minor modifications):

{{code "final.go" `/func makeHandler/` `/^}/`}}

The closure returned by `makeHandler` is a function that takes
an `http.ResponseWriter` and `http.Request` (in other
words, an `http.HandlerFunc`).
The closure extracts the `title` from the request path, and
validates it with the `validPath` regexp. If the
`title` is invalid, an error will be written to the
`ResponseWriter` using the `http.NotFound` function.
If the `title` is valid, the enclosed handler function
`fn` will be called with the `ResponseWriter`,
`Request`, and `title` as arguments.

Now we can wrap the handler functions with `makeHandler` in
`main`, before they are registered with the `http`
package:

{{code "final.go" `/func main/` `/^}/`}}

Finally we remove the calls to `getTitle` from the handler functions,
making them much simpler:

{{code "final.go" `/^func viewHandler/` `/^}/`}}
{{code "final.go" `/^func editHandler/` `/^}/`}}
{{code "final.go" `/^func saveHandler/` `/^}/`}}

---
Source: The Go project, https://go.dev/doc/articles/wiki/index. Licence: BSD 3-Clause, text CC BY 4.0.
