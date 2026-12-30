# LambdaFunctionalInterface

Prefer specialized functional interface types for primitives, for example
`IntToLongFunction` instead of `Function<Integer, Long>`, to avoid boxing
overhead.

---
Source: Error Prone by Google, https://errorprone.info/bugpattern/LambdaFunctionalInterface. Licence: Apache-2.0.
