# Synchronizing with Effects: You might not need an Effect

**Don't rush to add Effects to your components.** Keep in mind that Effects are typically used to "step out" of your React code and synchronize with some *external* system. This includes browser APIs, third-party widgets, network, and so on. If your Effect only adjusts some state based on other state, [you might not need an Effect.](/learn/you-might-not-need-an-effect)

---
Source: React documentation by Meta, https://react.dev/learn/synchronizing-with-effects. Licence: CC BY 4.0.
