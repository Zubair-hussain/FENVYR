# ScopeOnModule

Scopes on modules have no function and are often incorrectly assumed to apply
the scope to every binding method in the module. This check removes all scope
annotations from any class annotated with `@Module` or `@ProducerModule`.

---
Source: Error Prone by Google, https://errorprone.info/bugpattern/ScopeOnModule. Licence: Apache-2.0.
