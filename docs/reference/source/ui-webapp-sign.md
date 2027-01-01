# ui/internal/webapp/sign.go: source of Fenvyr

[Documentation](../README.md) · Source files

Every request carries its own code, in the header X-Fenvyr-Sign:  	TIME.NONCE.BODY.CODE  TIME is in milliseconds, NONCE is random, and BODY is the SHA-256 of what is sent. CODE is an HMAC-SHA256 over these and the address, made with a key that is new at every start and is never sent. So a code cannot be guessed, used for another request, or used twice.

## Functions

- [`newGuard`](../source/ui-webapp-sign-newguard.md) 
- [`code`](../source/ui-webapp-sign-code.md) 
- [`check`](../source/ui-webapp-sign-check.md) check reads the body only after the code has proved that the page sent it.
- [`first`](../source/ui-webapp-sign-first.md) first remembers a nonce until its time could no longer be accepted anyway.

[ui/internal/webapp/sign.go on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/sign.go)
