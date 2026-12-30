# MissingSummary

Javadocs on private and protected elements are required to contain a short
summary line. This is often the only part of the Javadoc that others will see
surfaced in various tools.

```java
/** @return deserialised proto */
public Proto parse(byte[] bytes) {
  ...
}
```

```java
/** Returns deserialised proto. */
public Proto parse(byte[] bytes) {
  ...
}
```

## Suppression

Suppress by applying `@SuppressWarnings("MissingSummary")` to the element being
documented.

---
Source: Error Prone by Google, https://errorprone.info/bugpattern/MissingSummary. Licence: Apache-2.0.
