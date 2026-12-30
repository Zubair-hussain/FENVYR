# prerenderToNodeStream: Troubleshooting

### My stream doesn't start until the entire app is rendered

The `prerenderToNodeStream` response waits for the entire app to finish rendering, including waiting for all Suspense boundaries to resolve, before resolving. It is designed for static site generation (SSG) ahead of time and does not support streaming more content as it loads.

To stream content as it loads, use a streaming server render API like [renderToPipeableStream](/reference/react-dom/server/renderToPipeableStream).

---
Source: React documentation by Meta, https://react.dev/reference/react-dom/static/prerenderToNodeStream. Licence: CC BY 4.0.
