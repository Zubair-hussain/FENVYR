# Monitoring C API: Managing the Monitoring State

Monitoring states can be managed with the help of monitoring scopes. A scope
would typically correspond to a Python function.

**`int PyMonitoring_EnterScope(PyMonitoringState *state_array, uint64_t *version, const uint8_t *event_types, Py_ssize_t length)`**

   Enter a monitored scope. `event_types` is an array of the event IDs for
   events that may be fired from the scope. For example, the ID of a `PY_START`
   event is the value `PY_MONITORING_EVENT_PY_START`, which is numerically equal
   to the base-2 logarithm of `sys.monitoring.events.PY_START`.
   `state_array` is an array with a monitoring state entry for each event in
   `event_types`, it is allocated by the user but populated by
   `PyMonitoring_EnterScope` with information about the activation state of
   the event. The size of `event_types` (and hence also of `state_array`)
   is given in `length`.

   The `version` argument is a pointer to a value which should be allocated
   by the user together with `state_array` and initialized to 0,
   and then set only by `PyMonitoring_EnterScope` itself. It allows this
   function to determine whether event states have changed since the previous call,
   and to return quickly if they have not.

   The scopes referred to here are lexical scopes: a function, class or method.
   `PyMonitoring_EnterScope` should be called whenever the lexical scope is
   entered. Scopes can be reentered, reusing the same *state_array* and *version*,
   in situations like when emulating a recursive Python function. When a code-like's
   execution is paused, such as when emulating a generator, the scope needs to
   be exited and re-entered.

   The macros for *event_types* are:

      * - Macro
        - Event
      * - .. c:macro:: PY_MONITORING_EVENT_BRANCH_LEFT
        - `BRANCH_LEFT`
      * - .. c:macro:: PY_MONITORING_EVENT_BRANCH_RIGHT
        - `BRANCH_RIGHT`
      * - .. c:macro:: PY_MONITORING_EVENT_CALL
        - `CALL`
      * - .. c:macro:: PY_MONITORING_EVENT_C_RAISE
        - `C_RAISE`
      * - .. c:macro:: PY_MONITORING_EVENT_C_RETURN
        - `C_RETURN`
      * - .. c:macro:: PY_MONITORING_EVENT_EXCEPTION_HANDLED
        - `EXCEPTION_HANDLED`
      * - .. c:macro:: PY_MONITORING_EVENT_INSTRUCTION
        - `INSTRUCTION`
      * - .. c:macro:: PY_MONITORING_EVENT_JUMP
        - `JUMP`
      * - .. c:macro:: PY_MONITORING_EVENT_LINE
        - `LINE`
      * - .. c:macro:: PY_MONITORING_EVENT_PY_RESUME
        - `PY_RESUME`
      * - .. c:macro:: PY_MONITORING_EVENT_PY_RETURN
        - `PY_RETURN`
      * - .. c:macro:: PY_MONITORING_EVENT_PY_START
        - `PY_START`
      * - .. c:macro:: PY_MONITORING_EVENT_PY_THROW
        - `PY_THROW`
      * - .. c:macro:: PY_MONITORING_EVENT_PY_UNWIND
        - `PY_UNWIND`
      * - .. c:macro:: PY_MONITORING_EVENT_PY_YIELD
        - `PY_YIELD`
      * - .. c:macro:: PY_MONITORING_EVENT_RAISE
        - `RAISE`
      * - .. c:macro:: PY_MONITORING_EVENT_RERAISE
        - `RERAISE`
      * - .. c:macro:: PY_MONITORING_EVENT_STOP_ITERATION
        - `STOP_ITERATION`
      * - .. c:macro:: PY_MONITORING_EVENT_BRANCH

             Deprecated since version 3.14
                Use `PY_MONITORING_EVENT_BRANCH_LEFT`
                and `PY_MONITORING_EVENT_BRANCH_RIGHT` instead.

        - `BRANCH_LEFT` and `BRANCH_RIGHT`

**`int PyMonitoring_ExitScope(void)`**

   Exit the last scope that was entered with `PyMonitoring_EnterScope`.

**`int PY_MONITORING_IS_INSTRUMENTED_EVENT(uint8_t ev)`**

   Return true if the event corresponding to the event ID *ev* is
   a `local event`.

   New in version 3.13

---
Source: Python documentation, https://docs.python.org/3/c-api/monitoring.html. Licence: PSF License 2, examples 0BSD.
