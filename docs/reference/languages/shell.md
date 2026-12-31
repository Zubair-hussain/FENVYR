# Shell support in Fenvyr

[Documentation](../README.md) · Languages

Files: `.sh, .bash`

## Finding errors

There is no compiler check for these files.

## Audit rules

- [S001: Downloads a script and runs it](../audit/s001-downloads-a-script-and-runs-it.md) (high)
- [S002: rm -rf on an unchecked variable](../audit/s002-rm-rf-on-an-unchecked-variable.md) (medium)
- [S003: Everyone can change these files](../audit/s003-everyone-can-change-these-files.md) (medium)
- [X002: Private key in the project](../audit/x002-private-key-in-the-project.md) (critical)
- [X003: Service key in the project](../audit/x003-service-key-in-the-project.md) (critical)
- [X004: Password written in the code](../audit/x004-password-written-in-the-code.md) (high)
