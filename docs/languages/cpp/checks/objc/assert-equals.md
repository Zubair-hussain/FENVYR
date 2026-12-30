# objc-assert-equals

Finds improper usages of `XCTAssertEqual` and `XCTAssertNotEqual` and replaces
them with `XCTAssertEqualObjects` or `XCTAssertNotEqualObjects`.

This makes tests less fragile, as many improperly rely on pointer equality for
strings that have equal values. This assumption is not guaranteed by the
language.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/objc/assert-equals.html. Licence: Apache-2.0 with LLVM exceptions.
