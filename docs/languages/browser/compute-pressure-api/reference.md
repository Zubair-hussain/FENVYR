# Compute Pressure API: Reference

### Interfaces

The following interfaces are present in the Compute Pressure API and the API surface is similar to other observers, such as `IntersectionObserver`, `MutationObserver`, or `PerformanceObserver`.

- `PressureObserver` (experimental)
  - : Notifies when the system's pressure changes for a specified number of sources (e.g., the CPU) at a predefined sample interval.
- `PressureRecord`
  - : Describes the pressure trend at a specific moment of transition.

### Permissions-Policy directive

- `Permissions-Policy`; the `compute-pressure` directive
  - : Controls access to the Compute Pressure API.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Compute_Pressure_API. Licence: CC BY-SA 2.5, code examples CC0.
