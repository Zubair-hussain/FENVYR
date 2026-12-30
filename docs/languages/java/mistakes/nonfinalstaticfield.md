# NonFinalStaticField

`static` fields should almost always be both `final` and deeply immutable.

Instead of:

```java
private static String FOO = "foo";
```

Prefer:

```java
private static final String FOO = "foo";
```

---
Source: Error Prone by Google, https://errorprone.info/bugpattern/NonFinalStaticField. Licence: Apache-2.0.
