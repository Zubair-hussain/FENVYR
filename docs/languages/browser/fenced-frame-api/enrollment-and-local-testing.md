# Fenced Frame API: Enrollment and local testing

Certain API features that create `FencedFrameConfig`s such as `Navigator.runAdAuction()` ([Protected Audience API](https://privacysandbox.google.com/private-advertising/protected-audience)) and `WindowSharedStorage.selectURL()` ([Shared Storage API](https://developer.mozilla.org/en-US/docs/Web/API/Shared_Storage_API)), as well as other features such as `Fence.reportEvent()`, require you to enroll your site in a [privacy sandbox enrollment process](https://developer.mozilla.org/en-US/docs/Web/Privacy/Guides/Privacy_sandbox#enrollment). If you don't do this, the API calls will fail with a console warning.

> [!NOTE]
> In Chrome, you can still test your fenced frame code locally without enrollment. To allow local testing, enable the following Chrome developer flag:
>
> `chrome://flags/#privacy-sandbox-enrollment-overrides`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Fenced_frame_API. Licence: CC BY-SA 2.5, code examples CC0.
