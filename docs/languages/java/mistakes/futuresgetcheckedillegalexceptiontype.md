# FuturesGetCheckedIllegalExceptionType

The passed exception type must not be a RuntimeException, and it must expose a
public constructor whose only parameters are of type String or Throwable.
getChecked will reject any other type with an IllegalArgumentException.

---
Source: Error Prone by Google, https://errorprone.info/bugpattern/FuturesGetCheckedIllegalExceptionType. Licence: Apache-2.0.
