# encoding/json/v2 Migration Guide: All-at-once

If the application is simple or has high risk tolerance (there is little consequence to the migration causing problems), then there may be no need for an elaborate migration process.
Simply update callsites to use `encoding/json/v2`, make sure the tests pass, and check it in.

If you do run into compatibility issues, the source of the difference may be clear from the change or error message, in which case you can set the [appropriate compatibility option](/pkg/encoding/json#DefaultOptionsV1).
If the source of the problem is not clear, you may want to use one of the approaches below to help troubleshoot.

This can also be a quick way to find and fix obvious issues (such as those identified by unit tests) before moving on to a more nuanced approach to track down the remainder.

---
Source: The Go project, https://go.dev/doc/jsonv2-migration. Licence: BSD 3-Clause, text CC BY 4.0.
