# MissingSuperCall

API providers may annotate a method with an annotation like
`androidx.annotation.CallSuper` or
`javax.annotation.OverridingMethodsMustInvokeSuper` to require that overriding
methods invoke the super method. This check enforces those annotations.

---
Source: Error Prone by Google, https://errorprone.info/bugpattern/MissingSuperCall. Licence: Apache-2.0.
