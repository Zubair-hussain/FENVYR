# Install ASP.NET Core and TypeScript: Create a new project

1. Choose **File**
2. Choose **New Project** (Ctrl + Shift + N)
3. Search for **.NET Core** in the project search bar
4. Select **ASP.NET Core Web Application** and press the _Next_ button

![Visual Studio Project Window Screenshot](/images/tutorials/aspnet/createwebapp.png)

5. Name your project and solution. After select the _Create_ button

![Visual Studio New Project Window Screenshot](/images/tutorials/aspnet/namewebapp.png)

6. In the last window, select the **Empty** template and press the _Create_ button

![Visual Studio Web Application Screenshot](/images/tutorials/aspnet/emptytemplate.png)

Run the application and make sure that it works.

![A screenshot of Edge showing "Hello World" as success](/images/tutorials/aspnet/workingsite.png)

### Set up the server

Open **Dependencies > Manage NuGet Packages > Browse.** Search and install `Microsoft.AspNetCore.StaticFiles` and `Microsoft.TypeScript.MSBuild`:

![The Visual Studio search for Nuget](/images/tutorials/aspnet/downloaddependency.png)

Open up your `Startup.cs` file and edit your `Configure` function to look like this:

```cs
public void Configure(IApplicationBuilder app, IHostEnvironment env)
{
    if (env.IsDevelopment())
    {
        app.UseDeveloperExceptionPage();
    }

    app.UseDefaultFiles();
    app.UseStaticFiles();
}
```

You may need to restart VS for the red squiggly lines below `UseDefaultFiles` and `UseStaticFiles` to disappear.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/tutorials/ASP.NET Core.html. Licence: CC BY 4.0, code MIT.
