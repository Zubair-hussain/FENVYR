# Type Object Structures: Number Object Structures

**`PyNumberMethods`**

   This structure holds pointers to the functions which an object uses to
   implement the number protocol.  Each function is used by the function of
   similar name documented in the `number` section.

   Here is the structure definition:

```python
typedef struct {
     binaryfunc nb_add;
     binaryfunc nb_subtract;
     binaryfunc nb_multiply;
     binaryfunc nb_remainder;
     binaryfunc nb_divmod;
     ternaryfunc nb_power;
     unaryfunc nb_negative;
     unaryfunc nb_positive;
     unaryfunc nb_absolute;
     inquiry nb_bool;
     unaryfunc nb_invert;
     binaryfunc nb_lshift;
     binaryfunc nb_rshift;
     binaryfunc nb_and;
     binaryfunc nb_xor;
     binaryfunc nb_or;
     unaryfunc nb_int;
     void *nb_reserved;
     unaryfunc nb_float;

     binaryfunc nb_inplace_add;
     binaryfunc nb_inplace_subtract;
     binaryfunc nb_inplace_multiply;
     binaryfunc nb_inplace_remainder;
     ternaryfunc nb_inplace_power;
     binaryfunc nb_inplace_lshift;
     binaryfunc nb_inplace_rshift;
     binaryfunc nb_inplace_and;
     binaryfunc nb_inplace_xor;
     binaryfunc nb_inplace_or;

     binaryfunc nb_floor_divide;
     binaryfunc nb_true_divide;
     binaryfunc nb_inplace_floor_divide;
     binaryfunc nb_inplace_true_divide;

     unaryfunc nb_index;

     binaryfunc nb_matrix_multiply;
     binaryfunc nb_inplace_matrix_multiply;
} PyNumberMethods;
```

   **Note:**

      Binary and ternary functions must check the type of all their operands,
      and implement the necessary conversions (at least one of the operands is
      an instance of the defined type).  If the operation is not defined for the
      given operands, binary and ternary functions must return
      `Py_NotImplemented`, if another error occurred they must return `NULL`
      and set an exception.

   **Note:**

      The `PyNumberMethods.nb_reserved` field should always be `NULL`.  It
      was previously called `nb_long`, and was renamed in
      Python 3.0.1.

**`binaryfunc PyNumberMethods.nb_add`**

**`binaryfunc PyNumberMethods.nb_subtract`**

**`binaryfunc PyNumberMethods.nb_multiply`**

**`binaryfunc PyNumberMethods.nb_remainder`**

**`binaryfunc PyNumberMethods.nb_divmod`**

**`ternaryfunc PyNumberMethods.nb_power`**

**`unaryfunc PyNumberMethods.nb_negative`**

**`unaryfunc PyNumberMethods.nb_positive`**

**`unaryfunc PyNumberMethods.nb_absolute`**

**`inquiry PyNumberMethods.nb_bool`**

**`unaryfunc PyNumberMethods.nb_invert`**

**`binaryfunc PyNumberMethods.nb_lshift`**

**`binaryfunc PyNumberMethods.nb_rshift`**

**`binaryfunc PyNumberMethods.nb_and`**

**`binaryfunc PyNumberMethods.nb_xor`**

**`binaryfunc PyNumberMethods.nb_or`**

**`unaryfunc PyNumberMethods.nb_int`**

**`void *PyNumberMethods.nb_reserved`**

**`unaryfunc PyNumberMethods.nb_float`**

**`binaryfunc PyNumberMethods.nb_inplace_add`**

**`binaryfunc PyNumberMethods.nb_inplace_subtract`**

**`binaryfunc PyNumberMethods.nb_inplace_multiply`**

**`binaryfunc PyNumberMethods.nb_inplace_remainder`**

**`ternaryfunc PyNumberMethods.nb_inplace_power`**

**`binaryfunc PyNumberMethods.nb_inplace_lshift`**

**`binaryfunc PyNumberMethods.nb_inplace_rshift`**

**`binaryfunc PyNumberMethods.nb_inplace_and`**

**`binaryfunc PyNumberMethods.nb_inplace_xor`**

**`binaryfunc PyNumberMethods.nb_inplace_or`**

**`binaryfunc PyNumberMethods.nb_floor_divide`**

**`binaryfunc PyNumberMethods.nb_true_divide`**

**`binaryfunc PyNumberMethods.nb_inplace_floor_divide`**

**`binaryfunc PyNumberMethods.nb_inplace_true_divide`**

**`unaryfunc PyNumberMethods.nb_index`**

**`binaryfunc PyNumberMethods.nb_matrix_multiply`**

**`binaryfunc PyNumberMethods.nb_inplace_matrix_multiply`**

---
Source: Python documentation, https://docs.python.org/3/c-api/typeobj.html. Licence: PSF License 2, examples 0BSD.
