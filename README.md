# Devcongen

`devcongen` generates a devcontainer from a single specification file. It allows
you to compose each element of devcontainer form several layers, as explained
below. This apprach makes you devcontainers composable, reusable, and
reproducable.

## Command

The command is invoked with a spec file:

```text
devcongen spec.yml <--target=dir> <--force>
```

At startup the generator checks if the data directory exists
(`~/.local/share/devcongen` on Linux, using the
[dirs](https://docs.rs/dirs/latest/dirs/) crate). If it doesn't exist, devcongen
creates it and populates it with some sample files.

For a project named `my-project` and the default target directory, generation
writes:

```text
.devcontainer/compose.yml
.devcontainer/devcontainer.env
.devcontainer/my-project/Dockerfile
.devcontainer/main-container/devcontainer.json
```

The target directory is configurable. `--force` continues to control whether an
existing target may be replaced.

Generation is transactional: the generator resolves and validates all layers,
merges all targets, and renders all output in memory before writing any file. If
a layer is missing or another fatal error occurs, no generated files are
written.

## Layer lookup

Layers can be referred to by name of by path:

- `<name>` refers to a file in `~/.local/share/devcongen/`
- `./some-file.json` refers to a file in the current directory
- `~/other-file.yml` is an absolute path

Layer names in the data directory are resolved deterministically:

```text
~/.local/share/devcongen/devcontainer/<name>.json
~/.local/share/devcongen/compose/<name>.yml
~/.local/share/devcongen/compose/<name>.yaml
~/.local/share/devcongen/dcokerfile/<name>.Dockerfile
```

The `devcontainer`, `compose`, and `docker` layers use their corresponding
directory and extension(s). The `compose` key can use either `.yml` or
`.yaml`. If both files exist for the same layer name, resolution fails as
ambiguous rather than choosing one implicitly.

## Spec format

A devcongen spec consists of 4 sections

- vars: template variables
- env: env variables
- devcontainer
- compose
- dockerfile

Of these, only `devcontainer` is mandatory.

The spec allows for multiple Dockerfiles, distinguished by name, which will be
written to `.devcontainer/<name>/Dockerfile`.

An example could look like:

```yaml
vars:
  name: my-project

env:
  DISPLAY: :0
  LANG: C.UTF-8

devcontainer:
  layers:
    - base
    - rust
  customizations:
    vscode:
      extensions:
        - DavidAnson.vscode-markdownlint

compose:
  layers:
    - base
  services:
    influxdb:
      image: influxdb:2.7

dockerfile:
  my-project:
    - alpine/from
    - alpine/base
    - devuser
    - rustup
```

Values next to the `layers`s of `devcontainer` and `compose` are final tweaks
that are merged into the final file.

A missing layer is fatal. Duplicate layer names are allowed and are processed
again in layers order, just like any other layer.

The three layers are independent. A layer name in one layers does not imply a
layer in another layers.

`env` variables are written to `.devcontainer/devcontainer.env`.

## `devcontainer.json` merging

Each devcontainer layer is a JSON object. Layers are merged in layers order:

- Objects are merged recursively by key.
- Scalar values are overwritten by the later layer.
- Arrays are concatenated in layers order and duplicate array values are
  removed, preserving the first occurrence.

The merge applies to every field, including nested objects and arrays. Duplicate
handling uses JSON value equality.

For example, a later layer can override `remoteUser`, add to `features`, and
extend `mounts` without replacing the complete parent object.

## `compose.yml` merging

Each Compose layer is a YAML mapping. Mapping values follow the same general
rules as `devcontainer.json`: nested mappings are merged recursively, scalar
values are overwritten by later layers, and arrays are concatenated and
deduplicated in layers order.

Compose services are merged by service name. If two layers define the same
service, their service mappings are recursively merged. A service defined only
in a later layer is added. Top-level Compose mappings, including `volumes` and
`networks`, use the same mapping rules.

The generator does not interpret package names or other application-specific
values in Compose files.

## Dockerfiles

Dockerfile layers are partial Dockerfiles. Dockerfiles are already layers (in
the docker sense), so they are simply concatenated.

The generator does not interpret the meaning of Docker commands or package
names. The generator does not collect, deduplicate, or otherwise analyze
packages.

Each Dockerfile has optional `instructions` which are added verbatim to the
Dockerfile.

## Variables and Templating

After each layer has been read, its contents are processed as a
[minijinja](https://docs.rs/minijinja/latest/minijinja/) template, with
injection of the `vars` from the specification.

## Validation and warnings

The generator must parse and resolve all three layerss before writing output.
Missing or ambiguous layers, and invalid JSON/YAML are fatal and produce no
output files. Error messages identify the section and layer file.

## Example specification files

The data folder contains a number of example specification files, which can be
called like e.g. `devcontainer rust-alpine`. These examples are meant for
testing, and not for production. Instead copy one to your project folder, and
adapt (you probably want to at least change the name).
