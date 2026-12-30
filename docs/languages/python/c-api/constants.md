# Constant identifiers for :cPy_GetConstant

:orphan:

The following macros are defined for use as arguments to
`Py_GetConstant`.

   All of the constant identifiers can be used when compiling for the
   `stable ABI`, since the version they were added in.

Numeric values are only given for projects which cannot use the constant
identifiers.

      - * Constant Identifier
        * Added in
        * Value
        * Returned object

      - * .. rst-class:: omit-stable-abi-note

          **`Py_CONSTANT_NONE`**

        * 3.13
        * `0`
        * `None`
      - * .. rst-class:: omit-stable-abi-note

          **`Py_CONSTANT_FALSE`**

        * 3.13
        * `1`
        * `False`
      - * .. rst-class:: omit-stable-abi-note

          **`Py_CONSTANT_TRUE`**

        * 3.13
        * `2`
        * `True`
      - * .. rst-class:: omit-stable-abi-note

          **`Py_CONSTANT_ELLIPSIS`**

        * 3.13
        * `3`
        * `Ellipsis`
      - * .. rst-class:: omit-stable-abi-note

          **`Py_CONSTANT_NOT_IMPLEMENTED`**

        * 3.13
        * `4`
        * `NotImplemented`
      - * .. rst-class:: omit-stable-abi-note

          **`Py_CONSTANT_ZERO`**

        * 3.13
        * `5`
        * `0`
      - * .. rst-class:: omit-stable-abi-note

          **`Py_CONSTANT_ONE`**

        * 3.13
        * `6`
        * `1`
      - * .. rst-class:: omit-stable-abi-note

          **`Py_CONSTANT_EMPTY_STR`**

        * 3.13
        * `7`
        * `''`
      - * .. rst-class:: omit-stable-abi-note

          **`Py_CONSTANT_EMPTY_BYTES`**

        * 3.13
        * `8`
        * `b''`
      - * .. rst-class:: omit-stable-abi-note

          **`Py_CONSTANT_EMPTY_TUPLE`**

        * 3.13
        * `9`
        * `()`

      - * .. c:macro:: Py_CONSTANT_Exc_ArithmeticError
        * 3.16
        * `10`
        * `ArithmeticError`
      - * .. c:macro:: Py_CONSTANT_Exc_AssertionError
        * 3.16
        * `11`
        * `AssertionError`
      - * .. c:macro:: Py_CONSTANT_Exc_AttributeError
        * 3.16
        * `12`
        * `AttributeError`
      - * .. c:macro:: Py_CONSTANT_Exc_BaseException
        * 3.16
        * `13`
        * `BaseException`
      - * .. c:macro:: Py_CONSTANT_Exc_BaseExceptionGroup
        * 3.16
        * `14`
        * `BaseExceptionGroup`
      - * .. c:macro:: Py_CONSTANT_Exc_BlockingIOError
        * 3.16
        * `15`
        * `BlockingIOError`
      - * .. c:macro:: Py_CONSTANT_Exc_BrokenPipeError
        * 3.16
        * `16`
        * `BrokenPipeError`
      - * .. c:macro:: Py_CONSTANT_Exc_BufferError
        * 3.16
        * `17`
        * `BufferError`
      - * .. c:macro:: Py_CONSTANT_Exc_BytesWarning
        * 3.16
        * `18`
        * `BytesWarning`
      - * .. c:macro:: Py_CONSTANT_Exc_ChildProcessError
        * 3.16
        * `19`
        * `ChildProcessError`
      - * .. c:macro:: Py_CONSTANT_Exc_ConnectionAbortedError
        * 3.16
        * `20`
        * `ConnectionAbortedError`
      - * .. c:macro:: Py_CONSTANT_Exc_ConnectionError
        * 3.16
        * `21`
        * `ConnectionError`
      - * .. c:macro:: Py_CONSTANT_Exc_ConnectionRefusedError
        * 3.16
        * `22`
        * `ConnectionRefusedError`
      - * .. c:macro:: Py_CONSTANT_Exc_ConnectionResetError
        * 3.16
        * `23`
        * `ConnectionResetError`
      - * .. c:macro:: Py_CONSTANT_Exc_DeprecationWarning
        * 3.16
        * `24`
        * `DeprecationWarning`
      - * .. c:macro:: Py_CONSTANT_Exc_EOFError
        * 3.16
        * `25`
        * `EOFError`
      - * .. c:macro:: Py_CONSTANT_Exc_EncodingWarning
        * 3.16
        * `26`
        * `EncodingWarning`
      - * .. c:macro:: Py_CONSTANT_Exc_Exception
        * 3.16
        * `27`
        * `Exception`
      - * .. c:macro:: Py_CONSTANT_Exc_FileExistsError
        * 3.16
        * `28`
        * `FileExistsError`
      - * .. c:macro:: Py_CONSTANT_Exc_FileNotFoundError
        * 3.16
        * `29`
        * `FileNotFoundError`
      - * .. c:macro:: Py_CONSTANT_Exc_FloatingPointError
        * 3.16
        * `30`
        * `FloatingPointError`
      - * .. c:macro:: Py_CONSTANT_Exc_FutureWarning
        * 3.16
        * `31`
        * `FutureWarning`
      - * .. c:macro:: Py_CONSTANT_Exc_GeneratorExit
        * 3.16
        * `32`
        * `GeneratorExit`
      - * .. c:macro:: Py_CONSTANT_Exc_ImportError
        * 3.16
        * `33`
        * `ImportError`
      - * .. c:macro:: Py_CONSTANT_Exc_ImportWarning
        * 3.16
        * `34`
        * `ImportWarning`
      - * .. c:macro:: Py_CONSTANT_Exc_IndentationError
        * 3.16
        * `35`
        * `IndentationError`
      - * .. c:macro:: Py_CONSTANT_Exc_IndexError
        * 3.16
        * `36`
        * `IndexError`
      - * .. c:macro:: Py_CONSTANT_Exc_InterruptedError
        * 3.16
        * `37`
        * `InterruptedError`
      - * .. c:macro:: Py_CONSTANT_Exc_IsADirectoryError
        * 3.16
        * `38`
        * `IsADirectoryError`
      - * .. c:macro:: Py_CONSTANT_Exc_KeyError
        * 3.16
        * `39`
        * `KeyError`
      - * .. c:macro:: Py_CONSTANT_Exc_KeyboardInterrupt
        * 3.16
        * `40`
        * `KeyboardInterrupt`
      - * .. c:macro:: Py_CONSTANT_Exc_LookupError
        * 3.16
        * `41`
        * `LookupError`
      - * .. c:macro:: Py_CONSTANT_Exc_MemoryError
        * 3.16
        * `42`
        * `MemoryError`
      - * .. c:macro:: Py_CONSTANT_Exc_ModuleNotFoundError
        * 3.16
        * `43`
        * `ModuleNotFoundError`
      - * .. c:macro:: Py_CONSTANT_Exc_NameError
        * 3.16
        * `44`
        * `NameError`
      - * .. c:macro:: Py_CONSTANT_Exc_NotADirectoryError
        * 3.16
        * `45`
        * `NotADirectoryError`
      - * .. c:macro:: Py_CONSTANT_Exc_NotImplementedError
        * 3.16
        * `46`
        * `NotImplementedError`
      - * .. c:macro:: Py_CONSTANT_Exc_OSError
        * 3.16
        * `47`
        * `OSError`
      - * .. c:macro:: Py_CONSTANT_Exc_OverflowError
        * 3.16
        * `48`
        * `OverflowError`
      - * .. c:macro:: Py_CONSTANT_Exc_PendingDeprecationWarning
        * 3.16
        * `49`
        * `PendingDeprecationWarning`
      - * .. c:macro:: Py_CONSTANT_Exc_PermissionError
        * 3.16
        * `50`
        * `PermissionError`
      - * .. c:macro:: Py_CONSTANT_Exc_ProcessLookupError
        * 3.16
        * `51`
        * `ProcessLookupError`
      - * .. c:macro:: Py_CONSTANT_Exc_RecursionError
        * 3.16
        * `52`
        * `RecursionError`
      - * .. c:macro:: Py_CONSTANT_Exc_ReferenceError
        * 3.16
        * `53`
        * `ReferenceError`
      - * .. c:macro:: Py_CONSTANT_Exc_ResourceWarning
        * 3.16
        * `54`
        * `ResourceWarning`
      - * .. c:macro:: Py_CONSTANT_Exc_RuntimeError
        * 3.16
        * `55`
        * `RuntimeError`
      - * .. c:macro:: Py_CONSTANT_Exc_RuntimeWarning
        * 3.16
        * `56`
        * `RuntimeWarning`
      - * .. c:macro:: Py_CONSTANT_Exc_StopAsyncIteration
        * 3.16
        * `57`
        * `StopAsyncIteration`
      - * .. c:macro:: Py_CONSTANT_Exc_StopIteration
        * 3.16
        * `58`
        * `StopIteration`
      - * .. c:macro:: Py_CONSTANT_Exc_SyntaxError
        * 3.16
        * `59`
        * `SyntaxError`
      - * .. c:macro:: Py_CONSTANT_Exc_SyntaxWarning
        * 3.16
        * `60`
        * `SyntaxWarning`
      - * .. c:macro:: Py_CONSTANT_Exc_SystemError
        * 3.16
        * `61`
        * `SystemError`
      - * .. c:macro:: Py_CONSTANT_Exc_SystemExit
        * 3.16
        * `62`
        * `SystemExit`
      - * .. c:macro:: Py_CONSTANT_Exc_TabError
        * 3.16
        * `63`
        * `TabError`
      - * .. c:macro:: Py_CONSTANT_Exc_TimeoutError
        * 3.16
        * `64`
        * `TimeoutError`
      - * .. c:macro:: Py_CONSTANT_Exc_TypeError
        * 3.16
        * `65`
        * `TypeError`
      - * .. c:macro:: Py_CONSTANT_Exc_UnboundLocalError
        * 3.16
        * `66`
        * `UnboundLocalError`
      - * .. c:macro:: Py_CONSTANT_Exc_UnicodeDecodeError
        * 3.16
        * `67`
        * `UnicodeDecodeError`
      - * .. c:macro:: Py_CONSTANT_Exc_UnicodeEncodeError
        * 3.16
        * `68`
        * `UnicodeEncodeError`
      - * .. c:macro:: Py_CONSTANT_Exc_UnicodeError
        * 3.16
        * `69`
        * `UnicodeError`
      - * .. c:macro:: Py_CONSTANT_Exc_UnicodeTranslateError
        * 3.16
        * `70`
        * `UnicodeTranslateError`
      - * .. c:macro:: Py_CONSTANT_Exc_UnicodeWarning
        * 3.16
        * `71`
        * `UnicodeWarning`
      - * .. c:macro:: Py_CONSTANT_Exc_UserWarning
        * 3.16
        * `72`
        * `UserWarning`
      - * .. c:macro:: Py_CONSTANT_Exc_ValueError
        * 3.16
        * `73`
        * `ValueError`
      - * .. c:macro:: Py_CONSTANT_Exc_Warning
        * 3.16
        * `74`
        * `Warning`
      - * .. c:macro:: Py_CONSTANT_Exc_ZeroDivisionError
        * 3.16
        * `75`
        * `ZeroDivisionError`
      - * .. c:macro:: Py_CONSTANT_BaseObject_Type
        * 3.16
        * `76`
        * `PyBaseObject_Type`
      - * .. c:macro:: Py_CONSTANT_Bool_Type
        * 3.16
        * `77`
        * `PyBool_Type`
      - * .. c:macro:: Py_CONSTANT_ByteArray_Type
        * 3.16
        * `78`
        * `PyByteArray_Type`
      - * .. c:macro:: Py_CONSTANT_Bytes_Type
        * 3.16
        * `79`
        * `PyBytes_Type`
      - * .. c:macro:: Py_CONSTANT_CFunction_Type
        * 3.16
        * `80`
        * `PyCFunction_Type`
      - * .. c:macro:: Py_CONSTANT_Capsule_Type
        * 3.16
        * `81`
        * `PyCapsule_Type`
      - * .. c:macro:: Py_CONSTANT_ClassMethodDescr_Type
        * 3.16
        * `82`
        * `PyClassMethodDescr_Type`
      - * .. c:macro:: Py_CONSTANT_Complex_Type
        * 3.16
        * `83`
        * `PyComplex_Type`
      - * .. c:macro:: Py_CONSTANT_DictProxy_Type
        * 3.16
        * `84`
        * `PyDictProxy_Type`
      - * .. c:macro:: Py_CONSTANT_Dict_Type
        * 3.16
        * `85`
        * `PyDict_Type`
      - * .. c:macro:: Py_CONSTANT_Ellipsis_Type
        * 3.16
        * `86`
        * `PyEllipsis_Type`
      - * .. c:macro:: Py_CONSTANT_Enum_Type
        * 3.16
        * `87`
        * `PyEnum_Type`
      - * .. c:macro:: Py_CONSTANT_Filter_Type
        * 3.16
        * `88`
        * `PyFilter_Type`
      - * .. c:macro:: Py_CONSTANT_Float_Type
        * 3.16
        * `89`
        * `PyFloat_Type`
      - * .. c:macro:: Py_CONSTANT_FrozenDict_Type
        * 3.16
        * `113`
        * `PyFrozenDict_Type`
      - * .. c:macro:: Py_CONSTANT_FrozenSet_Type
        * 3.16
        * `90`
        * `PyFrozenSet_Type`
      - * .. c:macro:: Py_CONSTANT_GenericAlias_Type
        * 3.16
        * `111`
        * `Py_GenericAliasType`
      - * .. c:macro:: Py_CONSTANT_GetSetDescr_Type
        * 3.16
        * `91`
        * `PyGetSetDescr_Type`
      - * .. c:macro:: Py_CONSTANT_List_Type
        * 3.16
        * `92`
        * `PyList_Type`
      - * .. c:macro:: Py_CONSTANT_Long_Type
        * 3.16
        * `93`
        * `PyLong_Type`
      - * .. c:macro:: Py_CONSTANT_Map_Type
        * 3.16
        * `94`
        * `PyMap_Type`
      - * .. c:macro:: Py_CONSTANT_MemberDescr_Type
        * 3.16
        * `95`
        * `PyMemberDescr_Type`
      - * .. c:macro:: Py_CONSTANT_MemoryView_Type
        * 3.16
        * `96`
        * `PyMemoryView_Type`
      - * .. c:macro:: Py_CONSTANT_MethodDescr_Type
        * 3.16
        * `97`
        * `PyMethodDescr_Type`
      - * .. c:macro:: Py_CONSTANT_Method_Type
        * 3.16
        * `112`
        * `PyMethod_Type`
      - * .. c:macro:: Py_CONSTANT_Module_Type
        * 3.16
        * `98`
        * `PyModule_Type`
      - * .. c:macro:: Py_CONSTANT_Property_Type
        * 3.16
        * `99`
        * `PyProperty_Type`
      - * .. c:macro:: Py_CONSTANT_Range_Type
        * 3.16
        * `100`
        * `PyRange_Type`
      - * .. c:macro:: Py_CONSTANT_Reversed_Type
        * 3.16
        * `101`
        * `PyReversed_Type`
      - * .. c:macro:: Py_CONSTANT_Set_Type
        * 3.16
        * `102`
        * `PySet_Type`
      - * .. c:macro:: Py_CONSTANT_Slice_Type
        * 3.16
        * `103`
        * `PySlice_Type`
      - * .. c:macro:: Py_CONSTANT_Super_Type
        * 3.16
        * `104`
        * `PySuper_Type`
      - * .. c:macro:: Py_CONSTANT_TraceBack_Type
        * 3.16
        * `105`
        * `PyTraceBack_Type`
      - * .. c:macro:: Py_CONSTANT_Tuple_Type
        * 3.16
        * `106`
        * `PyTuple_Type`
      - * .. c:macro:: Py_CONSTANT_Type_Type
        * 3.16
        * `107`
        * `PyType_Type`
      - * .. c:macro:: Py_CONSTANT_Unicode_Type
        * 3.16
        * `108`
        * `PyUnicode_Type`
      - * .. c:macro:: Py_CONSTANT_WrapperDescr_Type
        * 3.16
        * `109`
        * `PyWrapperDescr_Type`
      - * .. c:macro:: Py_CONSTANT_Zip_Type
        * 3.16
        * `110`
        * `PyZip_Type`

New in version 3.13

Changed in version 3.16

   Added over 100 `Py_CONSTANT_Exc_*` and `Py_CONSTANT_*_Type` constants
   for types, including exception types.
   See the "Added in" column in the table above.

---
Source: Python documentation, https://docs.python.org/3/c-api/constants.html. Licence: PSF License 2, examples 0BSD.
