# Tutorial: Developing a RESTful API with Go and Gin: Create a folder for your code

To begin, create a project for the code you'll write.

1. Open a command prompt and change to your home directory.

    On Linux or Mac:

    ```
    $ cd
    ```

    On Windows:

    ```
    C:\> cd %HOMEPATH%
    ```

2. Using the command prompt, create a directory for your code called
    web-service-gin.

    ```
    $ mkdir web-service-gin
    $ cd web-service-gin
    ```

3. Create a module in which you can manage dependencies.

    Run the `go mod init` command, giving it the path of the module your code
    will be in.

    ```
    $ go mod init example/web-service-gin
    go: creating new go.mod: module example/web-service-gin
    ```

    This command creates a go.mod file in which dependencies you add will be
    listed for tracking. For more about naming a module with a module path, see
    [Managing dependencies](/doc/modules/managing-dependencies#naming_module).

Next, you'll design data structures for handling data.

---
Source: The Go project, https://go.dev/doc/tutorial/web-service-gin. Licence: BSD 3-Clause, text CC BY 4.0.
