# Introduction: Handling non-existent pages

What if you visit
`/view/APageThatDoesntExist`? You'll see a page containing
HTML. This is because it ignores the error return value from
`loadPage` and continues to try and fill out the template
with no data. Instead, if the requested Page doesn't exist, it should
redirect the client to the edit Page so the content may be created:

{{code "part3-errorhandling.go" `/^func viewHandler/` `/^}/`}}

The `http.Redirect` function adds an HTTP status code of
`http.StatusFound` (302) and a `Location`
header to the HTTP response.

---
Source: The Go project, https://go.dev/doc/articles/wiki/index. Licence: BSD 3-Clause, text CC BY 4.0.
