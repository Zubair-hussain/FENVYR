# Tutorial: Developing a RESTful API with Go and Gin

This tutorial introduces the basics of writing a RESTful web service API with Go
and the [Gin Web Framework](https://gin-gonic.com/en/docs/) (Gin).

You'll get the most out of this tutorial if you have a basic familiarity with Go
and its tooling. If this is your first exposure to Go, please see
[Tutorial: Get started with Go](/doc/tutorial/getting-started)
for a quick introduction.

Gin simplifies many coding tasks associated with building web applications,
including web services. In this tutorial, you'll use Gin to route requests,
retrieve request details, and marshal JSON for responses.

In this tutorial, you will build a RESTful API server with two endpoints. Your
example project will be a repository of data about vintage jazz records.

The tutorial includes the following sections:

1. Design API endpoints.
2. Create a folder for your code.
3. Create the data.
4. Write a handler to return all items.
5. Write a handler to add a new item.
6. Write a handler to return a specific item.

**Note:** For other tutorials, see [Tutorials](/doc/tutorial/index.html).

To try this as an interactive tutorial you complete in Google Cloud Shell,
click the button below.

[![Open in Cloud Shell](https://gstatic.com/cloudssh/images/open-btn.png)](https://ide.cloud.google.com/?cloudshell_workspace=~&walkthrough_tutorial_url=https://raw.githubusercontent.com/golang/tour/master/tutorial/web-service-gin.md)

---
Source: The Go project, https://go.dev/doc/tutorial/web-service-gin. Licence: BSD 3-Clause, text CC BY 4.0.
