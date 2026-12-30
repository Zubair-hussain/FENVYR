# readability-identifier-naming: Options for Hungarian Notation

- [`HungarianNotation.General.TreatStructAsClass`](#readability-identifier-naming-hungarian-notation-general-treat-struct-as-class)
- [`HungarianNotation.DerivedType.Array`](#readability-identifier-naming-hungarian-notation-derived-type-array)
- [`HungarianNotation.DerivedType.Pointer`](#readability-identifier-naming-hungarian-notation-derived-type-pointer)
- [`HungarianNotation.DerivedType.FunctionPointer`](#readability-identifier-naming-hungarian-notation-derived-type-function-pointer)
- [`HungarianNotation.CString.CharPointer`](#readability-identifier-naming-hungarian-notation-c-string-char-pointer)
- [`HungarianNotation.CString.CharArray`](#readability-identifier-naming-hungarian-notation-c-string-char-array)
- [`HungarianNotation.CString.WideCharPointer`](#readability-identifier-naming-hungarian-notation-c-string-wide-char-pointer)
- [`HungarianNotation.CString.WideCharArray`](#readability-identifier-naming-hungarian-notation-c-string-wide-char-array)
- [`HungarianNotation.PrimitiveType.*`](#readability-identifier-naming-hungarian-notation-primitive-type)
- [`HungarianNotation.UserDefinedType.*`](#readability-identifier-naming-hungarian-notation-user-defined-type)

**`HungarianNotation.General.TreatStructAsClass`**

When defined, the check will treat naming of struct as a class.
Default is `false`.

**`HungarianNotation.DerivedType.Array`**

When defined, the check will ensure variable name will add the prefix with
the given string. Default is `a`.

**`HungarianNotation.DerivedType.Pointer`**

When defined, the check will ensure variable name will add the prefix with
the given string. Default is `p`.

**`HungarianNotation.DerivedType.FunctionPointer`**

When defined, the check will ensure variable name will add the prefix with
the given string. Default is `fn`.

Before:

```c++
// Array
int DataArray[2] = {0};

// Pointer
void *DataBuffer = NULL;

// FunctionPointer
typedef void (*FUNC_PTR)();
FUNC_PTR FuncPtr = NULL;
```

After:

```c++
// Array
int aDataArray[2] = {0};

// Pointer
void *pDataBuffer = NULL;

// FunctionPointer
typedef void (*FUNC_PTR)();
FUNC_PTR fnFuncPtr = NULL;
```

**`HungarianNotation.CString.CharPointer`**

When defined, the check will ensure variable name will add the prefix with
the given string. Default is `sz`.

**`HungarianNotation.CString.CharArray`**

When defined, the check will ensure variable name will add the prefix with
the given string. Default is `sz`.

**`HungarianNotation.CString.WideCharPointer`**

When defined, the check will ensure variable name will add the prefix with
the given string. Default is `wsz`.

**`HungarianNotation.CString.WideCharArray`**

When defined, the check will ensure variable name will add the prefix with
the given string. Default is `wsz`.

Before:

```c++
// CharPointer
const char *NamePtr = "Name";

// CharArray
const char NameArray[] = "Name";

// WideCharPointer
const wchar_t *WideNamePtr = L"Name";

// WideCharArray
const wchar_t WideNameArray[] = L"Name";
```

After:

```c++
// CharPointer
const char *szNamePtr = "Name";

// CharArray
const char szNameArray[] = "Name";

// WideCharPointer
const wchar_t *wszWideNamePtr = L"Name";

// WideCharArray
const wchar_t wszWideNameArray[] = L"Name";
```

**`HungarianNotation.PrimitiveType.*`**

When defined, the check will ensure variable name of involved primitive
types will add the prefix with the given string. The default prefixes are
defined in the default mapping table.

**`HungarianNotation.UserDefinedType.*`**

When defined, the check will ensure variable name of involved user-defined
types will add the prefix with the given string. The default prefixes are
defined in the default mapping table.

Before:

```c++
int8_t   ValueI8      = 0;
int16_t  ValueI16     = 0;
int32_t  ValueI32     = 0;
int64_t  ValueI64     = 0;
uint8_t  ValueU8      = 0;
uint16_t ValueU16     = 0;
uint32_t ValueU32     = 0;
uint64_t ValueU64     = 0;
float    ValueFloat   = 0.0;
double   ValueDouble  = 0.0;
ULONG    ValueUlong   = 0;
DWORD    ValueDword   = 0;
```

After:

```c++
int8_t   i8ValueI8    = 0;
int16_t  i16ValueI16  = 0;
int32_t  i32ValueI32  = 0;
int64_t  i64ValueI64  = 0;
uint8_t  u8ValueU8    = 0;
uint16_t u16ValueU16  = 0;
uint32_t u32ValueU32  = 0;
uint64_t u64ValueU64  = 0;
float    fValueFloat  = 0.0;
double   dValueDouble = 0.0;
ULONG    ulValueUlong = 0;
DWORD    dwValueDword = 0;
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/identifier-naming.html. Licence: Apache-2.0 with LLVM exceptions.
