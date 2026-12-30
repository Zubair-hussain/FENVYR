# Profile-guided optimization: Collecting representative profiles from production

Your production environment is the best source of representative profiles for your application, as described in [Collecting profiles](#collecting-profiles).

The simplest way to start with this is to add [net/http/pprof](https://pkg.go.dev/net/http/pprof) to your application and then fetch `/debug/pprof/profile?seconds=30` from an arbitrary instance of your service.
This is a great way to get started, but there are ways that this may be unrepresentative:

* This instance may not be doing anything at the moment it gets profiled, even though it is usually busy.

* Traffic patterns may change throughout the day, making behavior change throughout the day.

* Instances may perform long-running operations (e.g., 5 minutes doing operation A, then 5 minutes doing operation B, etc).
  A 30s profile will likely only cover a single operation type.

* Instances may not receive fair distributions of requests (some instances receive more of one type of request than others).

A more robust strategy is collecting multiple profiles at different times from different instances to limit the impact of differences between individual instance profiles.
Multiple profiles may then be [merged](#merging-profiles) into a single profile for use with PGO.

Many organizations run “continuous profiling” services that perform this kind of fleet-wide sampling profiling automatically, which could then be used as a source of profiles for PGO.

---
Source: The Go project, https://go.dev/doc/pgo. Licence: BSD 3-Clause, text CC BY 4.0.
