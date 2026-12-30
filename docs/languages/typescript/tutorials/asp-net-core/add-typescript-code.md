# Install ASP.NET Core and TypeScript: Add TypeScript code

Right click on `scripts` and click **New Item**. Then choose **TypeScript File** and name the file `app.ts`

![A highlight of the new folder](/images/tutorials/aspnet/tsfile.png)

### Add example code

Add the following code to the `app.ts` file.

```ts
function sayHello() {
  const compiler = (document.getElementById("compiler") as HTMLInputElement)
    .value;
  const framework = (document.getElementById("framework") as HTMLInputElement)
    .value;
  return `Hello from ${compiler} and ${framework}!`;
}
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/tutorials/ASP.NET Core.html. Licence: CC BY 4.0, code MIT.
