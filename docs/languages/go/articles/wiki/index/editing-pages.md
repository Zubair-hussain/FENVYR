# Introduction: Editing Pages

A wiki is not a wiki without the ability to edit pages. Let's create two new
handlers: one named `editHandler` to display an 'edit page' form,
and the other named `saveHandler` to save the data entered via the
form.

First, we add them to `main()`:

{{code "final-noclosure.go" `/^func main/` `/^}/`}}

The function `editHandler` loads the page
(or, if it doesn't exist, create an empty `Page` struct),
and displays an HTML form.

{{code "notemplate.go" `/^func editHandler/` `/^}/`}}

This function will work fine, but all that hard-coded HTML is ugly.
Of course, there is a better way.

---
Source: The Go project, https://go.dev/doc/articles/wiki/index. Licence: BSD 3-Clause, text CC BY 4.0.
