# ReturnAtTheEndOfVoidFunction

Detects no-op `return` statements in `void` functions when they occur at the end
of the method.

Instead of:

```java
public void stuff() {
  int x = 5;
  return;
}
```

do:

```java
public void stuff() {
  int x = 5;
}
```

---
Source: Error Prone by Google, https://errorprone.info/bugpattern/ReturnAtTheEndOfVoidFunction. Licence: Apache-2.0.
