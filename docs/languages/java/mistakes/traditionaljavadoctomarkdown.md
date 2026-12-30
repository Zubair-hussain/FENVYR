# TraditionalJavadocToMarkdown

Converts traditional Javadoc comments into Markdown Javadoc comments.

```java
/**
 * A method with Javadoc.
 *
 * @param x description
 */
public void foo(int x) {}
```

```java
/// A method with Javadoc.
///
/// @param x description
public void foo(int x) {}
```

---
Source: Error Prone by Google, https://errorprone.info/bugpattern/TraditionalJavadocToMarkdown. Licence: Apache-2.0.
