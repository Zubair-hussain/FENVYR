# RedundantOverride

An override of a method that delegates its implementation to the super method is
redundant, and can be removed.

For example, the `equals` method in the following class implementation can be
deleted.

```java
class Test {
  @Override
  public boolean equals(Object o) {
    return super.equals(o);
  }
}
```

---
Source: Error Prone by Google, https://errorprone.info/bugpattern/RedundantOverride. Licence: Apache-2.0.
