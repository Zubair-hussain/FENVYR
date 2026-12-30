# ReturnFromVoid

Methods which do not return anything should not have a `@return` tag.

```java
/**
 * Frobnicates.
 *
 * @return a frobnicator
 */
void frobnicator(int a) {
  ...
}
```

## Suppression

Suppress by applying `@SuppressWarnings("ReturnFromVoid")` to the element being
documented.

---
Source: Error Prone by Google, https://errorprone.info/bugpattern/ReturnFromVoid. Licence: Apache-2.0.
