# prerender: Troubleshooting

### My stream doesn't start until the entire app is rendered

The `prerender` response waits for the entire app to finish rendering, including waiting for all Suspense boundaries to resolve, before resolving. It is designed for static site generation (SSG) ahead of time and does not support streaming more content as it loads.

To stream content as it loads, use a streaming server render API like [renderToReadableStream](/reference/react-dom/server/renderToReadableStream).

---
Source: React documentation by Meta, https://react.dev/reference/react-dom/static/prerender. Licence: CC BY 4.0.
