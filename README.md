# Base devcontainer configuration

## Design Principles

1. Keep dev environment as close as possible to production.
2. Do _not_ aim at the smallest possible image size, because if all projects use the same base image, this doesn't matter much.
3. Each of the parts should be usable without the whole as much as possible (so the `Dockerfile`s without `docker-compose.yml`, and `docker-compose.yml` without `devcontainer.json`).
    1. Use `RUN` in `Dockerfile`s instead of `postCreateCommand`, `postStartCommand`, etc. in `devcontainer.json`.
    2. Define environment variables in `devcontainer.env` and use them in `docker-compose.yml`.
4. Use the same folder structure for each project, even though it is over-engineered for small projects (but than you probably don't need this tool anyway).


## Folder structure

I use three steps:

1. Support for [multiple](remote/advancedcontainers/connect-multiple-containers.md) `devcontainer.json`s (e.g. for a multirepo with frontend and backend development)
2. `docker-compose.yml` to link all services together
3. a `Dockerfile` for each service

This results in the following folder structure for each project:

```plaintext
.devcontainer/
  main-container/
    devcontainer.json
  docker-compose.yml
  app/
    Dockerfile
README.md
```

This example has one devcontainer (`main`) and one service (`app`).

In this simple case, just a single `devcontainer.json` would have been enough. But as soon as you have more than one service, you will be happy to have a `docker-compose.yml`. The use-case for multiple `devcontainer.json`s is less common. Of course, you can simplify this structure for small projects, if you want, which is easier than extending it for larger projects.

## Tips

A `docker-compose.yml` in the root folder could be derived from `.devcontainer/docker-compose.yml` for production use.