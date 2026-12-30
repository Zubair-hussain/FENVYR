# UnnecessaryAssignment

The `@Mock` annotation is used to automatically initialize mocks using
`MockitoAnnotations.initMocks`, or `MockitoJUnitRunner`.

Variables annotated this way should not be explicitly initialized, as this will
be overwritten by automatic initialization.

---
Source: Error Prone by Google, https://errorprone.info/bugpattern/UnnecessaryAssignment. Licence: Apache-2.0.
