# Zlib: zlib.crc64nvme(data[, value])

* `data` {string|Buffer|TypedArray|DataView} When `data` is a string,
  it will be encoded as UTF-8 before being used for computation.
* `value` {bigint} An optional starting value. It must be a 64-bit unsigned
  integer. **Default:** `0n`
* Returns: {bigint} A 64-bit unsigned integer containing the checksum.

Computes a 64-bit [Cyclic Redundancy Check][] checksum of `data` using the
CRC-64/NVME algorithm, which is defined by the
[NVM Command Set Specification][] and is also known as CRC-64/Rocksoft. If
`value` is specified, it is used as the starting value of the checksum,
otherwise, `0n` is used as the starting value. Passing the result of a
previous call as `value` continues the checksum, as with [`zlib.crc32()`][].

The checksum does not fit in a JavaScript number, so both `value` and the
return value are `bigint`s.

CRC-64/NVME is one of the checksum algorithms of Amazon S3 and of the
services that are compatible with it, where it covers a whole object, and it
protects the data of NVMe devices. Other 64-bit CRCs, such as the CRC-64/XZ
of the `.xz` file format, are different checksums and produce different
results for the same input.

The CRC algorithm is designed to compute checksums and to detect error
in data transmission. It's not suitable for cryptographic authentication.

Strings are encoded as UTF-8, in the same way as [`zlib.crc32()`][].

```mjs
import zlib from 'node:zlib';

let crc = zlib.crc64nvme('hello');  // 3708579534351778391n
crc = zlib.crc64nvme('world', crc);  // 8526996760370082803n
```

```cjs
const zlib = require('node:zlib');

let crc = zlib.crc64nvme('hello');  // 3708579534351778391n
crc = zlib.crc64nvme('world', crc);  // 8526996760370082803n
```

A checksum that is sent in an HTTP header, such as `x-amz-checksum-crc64nvme`,
is the Base64 encoding of its 8 bytes in big-endian order:

```mjs
import zlib from 'node:zlib';
import { Buffer } from 'node:buffer';

const buf = Buffer.alloc(8);
buf.writeBigUInt64BE(zlib.crc64nvme('123456789'));
console.log(buf.toString('base64'));  // Prints: rosUhgp5mIg=
```

```cjs
const zlib = require('node:zlib');
const { Buffer } = require('node:buffer');

const buf = Buffer.alloc(8);
buf.writeBigUInt64BE(zlib.crc64nvme('123456789'));
console.log(buf.toString('base64'));  // Prints: rosUhgp5mIg=
```

---
Source: Node.js documentation, https://nodejs.org/api/zlib.html. Licence: MIT.
