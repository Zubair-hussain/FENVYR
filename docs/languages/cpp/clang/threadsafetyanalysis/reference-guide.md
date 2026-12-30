# Thread Safety Analysis: Reference Guide

The thread safety analysis uses attributes to declare threading constraints.
Attributes must be attached to named declarations, such as classes, methods,
and data members. Users are *strongly advised* to define macros for the various
attributes; example definitions can be found in `mutexheader`, below.
The following documentation assumes the use of macros.

The attributes only control assumptions made by thread safety analysis and the
warnings it issues. They don't affect generated code or behavior at run-time.

For historical reasons, prior versions of thread safety used macro names that
were very lock-centric. These macros have since been renamed to fit a more
general capability model. The prior names are still in use, and will be
mentioned under the tag *previously* where appropriate.

### GUARDED_BY(...) and PT_GUARDED_BY(...)

`GUARDED_BY` is an attribute on data members, which declares that the data
member is protected by the given capability. Read operations on the data
require shared access, while write operations require exclusive access.

Multiple capabilities may be specified, subject to the following rules:
a writer must hold *all* listed capabilities exclusively, so holding *any one*
of them is sufficient to guarantee at least shared (read) access.

`PT_GUARDED_BY` is similar, but is intended for use on pointers and smart
pointers. There is no constraint on the data member itself, but the *data that
it points to* is protected by the given capabilities.

```c++
Mutex mu;
int *p1             GUARDED_BY(mu);
int *p2             PT_GUARDED_BY(mu);
unique_ptr<int> p3  PT_GUARDED_BY(mu);

void test() {
  p1 = 0;             // Warning!

  *p2 = 42;           // Warning!
  p2 = new int;       // OK.

  *p3 = 42;           // Warning!
  p3.reset(new int);  // OK.
}
```

A member of a nested struct or union, named or anonymous, may also name a
member of the enclosing struct, which is resolved on the enclosing object through
which the guarded member is reached.

When multiple capabilities are listed:

- **Write** access requires all listed capabilities to be held exclusively.
- **Read** access requires at least one of them to be held (shared or exclusive).

```c++
Mutex mu1, mu2;
int a GUARDED_BY(mu1, mu2);

void reader() REQUIRES_SHARED(mu1) {
  int x = a;   // OK: at least one capability is held.
  a = 0;       // Warning!  Writing requires both mu1 and mu2.
}

void writer() REQUIRES(mu1, mu2) {
  a = 0;       // OK: both capabilities are held exclusively.
}
```

### REQUIRES(...), REQUIRES_SHARED(...)

*Previously*: `EXCLUSIVE_LOCKS_REQUIRED`, `SHARED_LOCKS_REQUIRED`

`REQUIRES` is an attribute on functions, methods or function parameters of
reference to `scoped_capability`-annotated type, which
declares that the calling thread must have exclusive access to the given
capabilities. More than one capability may be specified. The capabilities
must be held on entry to the function, *and must still be held on exit*.
Additionally, if the attribute is on a function parameter, it declares that
the scoped capability manages the specified capabilities in the given order.

`REQUIRES_SHARED` is similar, but requires only shared access.

```c++
Mutex mu1, mu2;
int a GUARDED_BY(mu1);
int b GUARDED_BY(mu2);

void foo() REQUIRES(mu1, mu2) {
  a = 0;
  b = 0;
}

void test() {
  mu1.Lock();
  foo();         // Warning!  Requires mu2.
  mu1.Unlock();
}

void require(MutexLocker& scope REQUIRES(mu1)) {
  scope.Unlock();
  a = 0; // Warning!  Requires mu1.
  scope.Lock();
}

void testParameter() {
  MutexLocker scope(&mu1), scope2(&mu2);
  require(scope2); // Warning! Mutex managed by 'scope2' is 'mu2' instead of 'mu1'
  require(scope); // OK.
  scope.Unlock();
  require(scope); // Warning!  Requires mu1.
}
```

### ACQUIRE(...), ACQUIRE_SHARED(...), RELEASE(...), RELEASE_SHARED(...), RELEASE_GENERIC(...)

*Previously*: `EXCLUSIVE_LOCK_FUNCTION`, `SHARED_LOCK_FUNCTION`,
`UNLOCK_FUNCTION`

`ACQUIRE` and `ACQUIRE_SHARED` are attributes on functions, methods
or function parameters of reference to `scoped_capability`-annotated type,
which declare that the function acquires a capability, but does not release it.
The given capability must not be held on entry, and will be held on exit
(exclusively for `ACQUIRE`, shared for `ACQUIRE_SHARED`).
Additionally, if the attribute is on a function parameter, it declares that
the scoped capability manages the specified capabilities in the given order.

`RELEASE`, `RELEASE_SHARED`, and `RELEASE_GENERIC` declare that the
function releases the given capability. The capability must be held on entry
(exclusively for `RELEASE`, shared for `RELEASE_SHARED`, exclusively or
shared for `RELEASE_GENERIC`), and will no longer be held on exit.

```c++
Mutex mu;
MyClass myObject GUARDED_BY(mu);

void lockAndInit() ACQUIRE(mu) {
  mu.Lock();
  myObject.init();
}

void cleanupAndUnlock() RELEASE(mu) {
  myObject.cleanup();
}                          // Warning!  Need to unlock mu.

void test() {
  lockAndInit();
  myObject.doSomething();
  cleanupAndUnlock();
  myObject.doSomething();  // Warning, mu is not locked.
}

void release(MutexLocker& scope RELEASE(mu)) {
}                          // Warning!  Need to unlock mu.

void testParameter() {
  MutexLocker scope(&mu);
  release(scope);
}
```

If no argument is passed to `ACQUIRE` or `RELEASE`, then the argument is
assumed to be `this`, and the analysis will not check the body of the
function. This pattern is intended for use by classes which hide locking
details behind an abstract interface. For example:

```c++
template <class T>
class CAPABILITY("mutex") Container {
private:
  Mutex mu;
  T* data;

public:
  // Hide mu from public interface.
  void Lock()   ACQUIRE() { mu.Lock(); }
  void Unlock() RELEASE() { mu.Unlock(); }

  T& getElem(int i) { return data[i]; }
};

void test() {
  Container<int> c;
  c.Lock();
  int i = c.getElem(0);
  c.Unlock();
}
```

### EXCLUDES(...)

*Previously*: `LOCKS_EXCLUDED`

`EXCLUDES` is an attribute on functions, methods or function parameters
of reference to `scoped_capability`-annotated type, which declares that
the caller must *not* hold the given capabilities. This annotation is
used to prevent deadlock. Many mutex implementations are not re-entrant, so
deadlock can occur if the function acquires the mutex a second time.
Additionally, if the attribute is on a function parameter, it declares that
the scoped capability manages the specified capabilities in the given order.

```c++
Mutex mu;
int a GUARDED_BY(mu);

void clear() EXCLUDES(mu) {
  mu.Lock();
  a = 0;
  mu.Unlock();
}

void reset() {
  mu.Lock();
  clear();     // Warning!  Caller cannot hold 'mu'.
  mu.Unlock();
}

void exclude(MutexLocker& scope LOCKS_EXCLUDED(mu)) {
  scope.Unlock(); // Warning! mu is not locked.
  scope.Lock();
} // Warning! mu still held at the end of function.

void testParameter() {
  MutexLocker scope(&mu);
  exclude(scope); // Warning, mu is held.
}
```

Unlike `REQUIRES`, `EXCLUDES` is optional. The analysis will not issue a
warning if the attribute is missing, which can lead to false negatives in some
cases. This issue is discussed further in `negative`.

### NO_THREAD_SAFETY_ANALYSIS

`NO_THREAD_SAFETY_ANALYSIS` is an attribute on functions or methods, which
turns off thread safety checking for that method. It provides an escape hatch
for functions which are either (1) deliberately thread-unsafe, or (2) are
thread-safe, but too complicated for the analysis to understand. Reasons for
(2) will be described in the `limitations`, below.

```c++
class Counter {
  Mutex mu;
  int a GUARDED_BY(mu);

  void unsafeIncrement() NO_THREAD_SAFETY_ANALYSIS { a++; }
};
```

Unlike the other attributes, `NO_THREAD_SAFETY_ANALYSIS` is not part of the
interface of a function, and should thus be placed on the function definition
(in the `.cc` or `.cpp` file) rather than on the function declaration
(in the header).

### RETURN_CAPABILITY(c)

*Previously*: `LOCK_RETURNED`

`RETURN_CAPABILITY` is an attribute on functions or methods, which declares
that the function returns a reference to the given capability. It is used to
annotate getter methods that return mutexes.

```c++
class MyClass {
private:
  Mutex mu;
  int a GUARDED_BY(mu);

public:
  Mutex* getMu() RETURN_CAPABILITY(mu) { return &mu; }

  // analysis knows that getMu() == mu
  void clear() REQUIRES(getMu()) { a = 0; }
};
```

### ACQUIRED_BEFORE(...), ACQUIRED_AFTER(...)

`ACQUIRED_BEFORE` and `ACQUIRED_AFTER` are attributes on member
declarations, specifically declarations of mutexes or other capabilities.
These declarations enforce a particular order in which the mutexes must be
acquired, in order to prevent deadlock.

```c++
Mutex m1;
Mutex m2 ACQUIRED_AFTER(m1);

// Alternative declaration
// Mutex m2;
// Mutex m1 ACQUIRED_BEFORE(m2);

void foo() {
  m2.Lock();
  m1.Lock();  // Warning!  m2 must be acquired after m1.
  m1.Unlock();
  m2.Unlock();
}
```

### CAPABILITY(\<string>)

*Previously*: `LOCKABLE`

`CAPABILITY` is an attribute on classes, which specifies that objects of the
class can be used as a capability. The string argument specifies the kind of
capability in error messages, e.g. `"mutex"`. See the `Container` example
given above, or the `Mutex` class in `mutexheader`.

### REENTRANT_CAPABILITY

`REENTRANT_CAPABILITY` is an attribute on capability classes, denoting that
they are reentrant. Marking a capability as reentrant means that acquiring the
same capability multiple times is safe. Acquiring the same capability with
different access privileges (exclusive vs. shared) again is not considered
reentrant by the analysis.

Note: In many cases this attribute is only required where a capability is
acquired reentrant within the same function, such as via macros or other
helpers. Otherwise, best practice is to avoid explicitly acquiring a capability
multiple times within the same function, and letting the analysis produce
warnings on double-acquisition attempts.

### SCOPED_CAPABILITY

*Previously*: `SCOPED_LOCKABLE`

`SCOPED_CAPABILITY` is an attribute on classes that implement RAII-style
locking, in which a capability is acquired in the constructor, and released in
the destructor. Such classes require special handling because the constructor
and destructor refer to the capability via different names; see the
`MutexLocker` class in `mutexheader`, below.

Scoped capabilities are treated as capabilities that are implicitly acquired
on construction and released on destruction. They are associated with
the set of (regular) capabilities named in thread safety attributes on the
constructor or function returning them by value (using C++17 guaranteed copy
elision). Acquire-type attributes on other member functions are treated as
applying to that set of associated capabilities, while `RELEASE` implies that
a function releases all associated capabilities in whatever mode they're held.

### TRY_ACQUIRE(\<bool>, ...), TRY_ACQUIRE_SHARED(\<bool>, ...)

*Previously:* `EXCLUSIVE_TRYLOCK_FUNCTION`, `SHARED_TRYLOCK_FUNCTION`

These are attributes on a function or method that tries to acquire the given
capability, and returns a boolean value indicating success or failure.
The first argument must be `true` or `false`, to specify which return value
indicates success, and the remaining arguments are interpreted in the same way
as `ACQUIRE`. See `mutexheader`, below, for example uses.

Because the analysis doesn't support conditional locking, a capability is
treated as acquired after the first branch on the return value of a try-acquire
function.

```c++
Mutex mu;
int a GUARDED_BY(mu);

void foo() {
  bool success = mu.TryLock();
  a = 0;         // Warning, mu is not locked.
  if (success) {
    a = 0;       // Ok.
    mu.Unlock();
  } else {
    a = 0;       // Warning, mu is not locked.
  }
}
```

### ASSERT_CAPABILITY(...) and ASSERT_SHARED_CAPABILITY(...)

*Previously:* `ASSERT_EXCLUSIVE_LOCK`, `ASSERT_SHARED_LOCK`

These are attributes on a function or method which asserts the calling thread
already holds the given capability, for example, by performing a run-time test
and terminating if the capability is not held. Presence of this annotation
causes the analysis to assume the capability is held after calls to the
annotated function. See `mutexheader`, below, for example uses.

### GUARDED_VAR and PT_GUARDED_VAR

Use of these attributes has been deprecated.

### Function Pointers

Thread safety attributes may also be applied to variables, fields, and
parameters of function pointer (or, in C++, function reference) type. The
attributes describe the locking behavior of calling through that pointer, and
the analysis will check calls through the pointer accordingly.

```c++
Mutex mu;
int x GUARDED_BY(mu);

void (*lock_fn)(void)   ACQUIRE(mu);
void (*unlock_fn)(void) RELEASE(mu);

struct Ops {
  void (*read)(void) REQUIRES(mu);
};

void test(Ops *ops) {
  lock_fn();
  x = 1;
  ops->read();
  unlock_fn();
}

void visit_all(void (*visit)(int) REQUIRES(mu), int n) {
  lock_fn();
  visit(n); // OK: 'mu' is held here
  unlock_fn();
}
```

Note that the attributes are on the *variable* (or field, or parameter), not on
the function pointer type. Assigning a function with different (or no)
attributes to an annotated function pointer variable is not diagnosed. The
analysis trusts the annotations on the variable at the call site.

This support is limited to plain function pointers and function references.
Pointers-to-member functions, blocks, and wrapper types such as `std::function`
are not supported yet.

### Warning flags

- `-Wthread-safety`:  Umbrella flag which turns on the following:

  - `-Wthread-safety-attributes`: Semantic checks for thread safety attributes.
  - `-Wthread-safety-analysis`: The core analysis.

  `-Wthread-safety-precise`: Requires that mutex expressions match precisely.
  : This warning can be disabled for code which has a lot of aliases.

  - `-Wthread-safety-reference`: Checks when guarded members are passed or
    returned by reference.

- `-Wthread-safety-pointer`: Checks when passing or returning pointers to
  guarded variables, or pointers to guarded data, as function argument or
  return value respectively.

`negative` are an experimental feature, which are enabled with:

- `-Wthread-safety-negative`: Negative capabilities. Off by default.

When new features and checks are added to the analysis, they can often introduce
additional warnings. Those warnings are initially released as *beta* warnings
for a period of time, after which they are migrated into the standard analysis.

- `-Wthread-safety-beta`: New features. Off by default.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ThreadSafetyAnalysis.html. Licence: Apache-2.0 with LLVM exceptions.
