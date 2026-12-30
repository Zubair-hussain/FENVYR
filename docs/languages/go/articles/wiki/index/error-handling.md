# Introduction: Error handling

There are several places in our program where errors are being ignored.  This
is bad practice, not least because when an error does occur the program will
have unintended behavior. A better solution is to handle the errors and return
an error message to the user. That way if something does go wrong, the server
will function exactly how we want and the user can be notified.

First, let's handle the errors in `renderTemplate`:

{{code "final-parsetemplate.go" `/^func renderTemplate/` `/^}/`}}

The `http.Error` function sends a specified HTTP response code
(in this case "Internal Server Error") and error message.
Already the decision to put this in a separate function is paying off.

Now let's fix up `saveHandler`:

{{code "part3-errorhandling.go" `/^func saveHandler/` `/^}/`}}

Any errors that occur during `p.save()` will be reported
to the user.

---
Source: The Go project, https://go.dev/doc/articles/wiki/index. Licence: BSD 3-Clause, text CC BY 4.0.
