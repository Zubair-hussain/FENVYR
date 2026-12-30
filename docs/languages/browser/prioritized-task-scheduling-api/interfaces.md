# Prioritized Task Scheduling API: Interfaces

- `Scheduler`
  - : Contains the `postTask()` and `yield()` methods for adding prioritized tasks to be scheduled.
    An instance of this interface is available on the `Window` or `WorkerGlobalScope` global objects (`globalThis.scheduler`).
- `TaskController`
  - : Supports both aborting a task and changing its priority.
- `TaskSignal`
  - : A signal object that allows you to abort a task and change its priority, if required, using a `TaskController` object.
- `TaskPriorityChangeEvent`
  - : The interface for the `prioritychange` event, which is sent when the priority for a task is changed.

> [!NOTE]
> If the [task priority](#task_priorities) never needs to be changed, you can use an `AbortController` and its associated `AbortSignal` instead of `TaskController` and `TaskSignal`.

### Extensions to other interfaces

- `Window.scheduler` and `WorkerGlobalScope.scheduler`
  - : These properties are the entry points for using the `Scheduler.postTask()` method in a window or a worker scope, respectively.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Prioritized_Task_Scheduling_API. Licence: CC BY-SA 2.5, code examples CC0.
