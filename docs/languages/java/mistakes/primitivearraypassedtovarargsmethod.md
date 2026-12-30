# PrimitiveArrayPassedToVarargsMethod

When you pass a primitive array as the only argument to a varargs method, the
primitive array is autoboxed into a single-element Object array. This is usually
not what was intended.

---
Source: Error Prone by Google, https://errorprone.info/bugpattern/PrimitiveArrayPassedToVarargsMethod. Licence: Apache-2.0.
