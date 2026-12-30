# Introduction to Go 1.24: Changes to the language

Go 1.24 now fully supports [generic type aliases](/issue/46477): a type alias
may be parameterized like a defined type.
See the [language spec](/ref/spec#Alias_declarations) for details.
For now, the feature can be disabled by setting `GOEXPERIMENT=noaliastypeparams`;
but the `aliastypeparams` setting will be removed for Go 1.25.

---
Source: The Go project, https://go.dev/doc/go1.24. Licence: BSD 3-Clause, text CC BY 4.0.
