# BigDecimalEquals

`BigDecimal`'s equals method compares the scale of the representation as well as
the numeric value, which may not be expected.

```java
BigDecimal a = new BigDecimal("1.0");
BigDecimal b = new BigDecimal("1.00");
a.equals(b); // false!
```

---
Source: Error Prone by Google, https://errorprone.info/bugpattern/BigDecimalEquals. Licence: Apache-2.0.
