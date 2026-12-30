# The Very High Level Layer: Stack Effects

**See also:**
   `dis.stack_effect`

**`PY_INVALID_STACK_EFFECT`**

   Sentinel value representing an invalid stack effect.

   This is currently equivalent to `INT_MAX`.

   New in version 3.8

**`int PyCompile_OpcodeStackEffect(int opcode, int oparg)`**

   Compute the stack effect of *opcode* with argument *oparg*.

   On success, this function returns the stack effect; on failure, this
   returns `PY_INVALID_STACK_EFFECT`.

   New in version 3.4

**`int PyCompile_OpcodeStackEffectWithJump(int opcode, int oparg, int jump)`**

   Similar to `PyCompile_OpcodeStackEffect`, but don't include the
   stack effect of jumping if *jump* is zero.

   If *jump* is `0`, this will not include the stack effect of jumping, but
   if *jump* is `1` or `-1`, this will include it.

   On success, this function returns the stack effect; on failure, this
   returns `PY_INVALID_STACK_EFFECT`.

   New in version 3.8

---
Source: Python documentation, https://docs.python.org/3/c-api/veryhigh.html. Licence: PSF License 2, examples 0BSD.
