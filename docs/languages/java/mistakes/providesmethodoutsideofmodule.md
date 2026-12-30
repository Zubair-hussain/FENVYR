# ProvidesMethodOutsideOfModule

Guice `@Provides` methods annotate methods that are used as a means of declaring
bindings. However, this is only helpful inside of a module. Methods outside of
these modules are not used for binding declaration.

---
Source: Error Prone by Google, https://errorprone.info/bugpattern/ProvidesMethodOutsideOfModule. Licence: Apache-2.0.
