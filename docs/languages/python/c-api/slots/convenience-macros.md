# Definition slots: Convenience macros

**`PySlot_DATA(name, value)`**

             PySlot_FUNC(name, value)
             PySlot_SIZE(name, value)
             PySlot_INT64(name, value)
             PySlot_UINT64(name, value)
             PySlot_STATIC_DATA(name, value)

   Convenience macros to define `PySlot` structures with
   `PySlot.sl_id` and a particular union member set.

   `PySlot_STATIC_DATA` sets the `PySlot_STATIC` flag;
   others set no flags.

   Note that these macros use *designated initializers*, a C language feature
   that C++ added in the 2020 version of the standard.
   If your code needs to be compatible with C++11 or older,
   use `PySlot_PTR` instead.

   Defined as:

```python
#define PySlot_DATA(NAME, VALUE) \
   {.sl_id=NAME, .sl_ptr=(void*)(VALUE)}

#define PySlot_FUNC(NAME, VALUE) \
   {.sl_id=NAME, .sl_func=(VALUE)}

#define PySlot_SIZE(NAME, VALUE) \
   {.sl_id=NAME, .sl_size=(VALUE)}

#define PySlot_INT64(NAME, VALUE) \
   {.sl_id=NAME, .sl_int64=(VALUE)}

#define PySlot_UINT64(NAME, VALUE) \
   {.sl_id=NAME, .sl_uint64=(VALUE)}

#define PySlot_STATIC_DATA(NAME, VALUE) \
   {.sl_id=NAME, .sl_flags=PySlot_STATIC, .sl_ptr=(VALUE)}
```

   New in version 3.15

**`PySlot_END`**

   Convenience macro to mark the end of a `PySlot` array.

   Defined as:

```python
#define PySlot_END {0}
```

   New in version 3.15

**`PySlot_PTR(name, value)`**

             PySlot_PTR_STATIC(name, value)

   Convenience macros for use in C++11-compatible code.
   This version of C++ does not allow setting arbitrary union members in
   literals; instead, these macros set the `PySlot_INTPTR` flag and cast
   the value to `(void*)`.

   Defined as:

```python
#define PySlot_PTR(NAME, VALUE) \
   {NAME, PySlot_INTPTR, {0}, {(void*)(VALUE)}}

#define PySlot_PTR_STATIC(NAME, VALUE) \
   {NAME, PySlot_INTPTR|PySlot_STATIC, {0}, {(void*)(VALUE)}}
```

   New in version 3.15

---
Source: Python documentation, https://docs.python.org/3/c-api/slots.html. Licence: PSF License 2, examples 0BSD.
