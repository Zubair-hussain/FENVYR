# TruthConstantAsserts

The arguments to assertThat method is a constant. It should be a variable or a
method invocation. For eg. switch assertThat(1).isEqualTo(methodCall()) to
assertThat(methodCall()).isEqualTo(1).

---
Source: Error Prone by Google, https://errorprone.info/bugpattern/TruthConstantAsserts. Licence: Apache-2.0.
