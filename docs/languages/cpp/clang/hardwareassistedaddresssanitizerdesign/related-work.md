# Hardware-assisted AddressSanitizer Design Documentation: Related Work

- [SPARC ADI][sparc adi] and [Arm MTE][arm mte] implement a similar tool mostly in hardware.
- [Effective and Efficient Memory Protection Using Dynamic Tainting][effective and efficient memory protection using dynamic tainting] discusses
  similar approaches ("lock & key").
- [Watchdog][watchdog] discussed a heavier, but still somewhat similar
  "lock & key" approach.
- *TODO: add more "related work" links. Suggestions are welcome.*

[address tagging]: http://infocenter.arm.com/help/index.jsp?topic=/com.arm.doc.den0024a/ch12s05s01.html
[addresssanitizer paper]: https://www.usenix.org/system/files/conference/atc12/atc12-final39.pdf
[arm mte]: https://developer.arm.com/documentation/108035/0100/Introduction-to-the-Memory-Tagging-Extension
[effective and efficient memory protection using dynamic tainting]: https://www.cc.gatech.edu/~orso/papers/clause.doudalis.orso.prvulovic.pdf
[linear address masking]: https://software.intel.com/content/www/us/en/develop/download/intel-architecture-instruction-set-extensions-programming-reference.html
[sparc adi]: https://lazytyped.blogspot.com/2017/09/getting-started-with-adi.html
[watchdog]: https://www.cis.upenn.edu/acg/papers/isca12_watchdog.pdf

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HardwareAssistedAddressSanitizerDesign.html. Licence: Apache-2.0 with LLVM exceptions.
