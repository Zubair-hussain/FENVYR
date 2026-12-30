# Label scopes

Labels are declared by labeled statements and are
used in the "break",
"continue", and
"goto" statements.
It is illegal to define a label that is never used.
In contrast to other identifiers, labels are not block scoped and do
not conflict with identifiers that are not labels. The scope of a label
is the body of the function in which it is declared and excludes
the body of any nested function.

---
Source: The Go project, https://go.dev/ref/spec. Licence: BSD 3-Clause, text CC BY 4.0.
