# kivo

A developer-first API CLI for interacting with REST APIs directly from the terminal.

`kivo` helps teams replace scattered curl commands and bulky API clients with a project-aware CLI that lives alongside the codebase.

## Features

- 🚀 Project-based configuration
- 🌍 Multiple environments
- 🔍 Automatic project discovery
- 📡 Send HTTP requests
- 🔐 Authentication (coming soon)
- 📚 API collections (coming soon)
- 🎨 Beautiful terminal output
- 🖥️ Interactive TUI (planned)

## Why?

Most API clients store configuration globally.

`kivo` stores everything inside your project.

```
my-api/
├── src/
├── Cargo.toml
└── .kivo/
    ├── config.toml
    ├── environments.toml
    └── collections/
```

Every repository carries its own API configuration, making onboarding and collaboration much easier.

## Installation

```bash
cargo install kivo
```

## Getting Started

Initialize a project:

```bash
kivo init
```

Add an environment:

```bash
kivo env add local http://localhost:8080
```

Use the environment:

```bash
kivo env use local
```

List environments:

```bash
kivo env list
```

Send a request:

```bash
kivo request GET /users
```

## Roadmap

- [x] Project initialization
- [x] Environment management
- [ ] HTTP requests
- [ ] Authentication
- [ ] Collections
- [ ] OpenAPI import
- [ ] gRPC support
- [ ] Syntax highlighting
- [ ] Ratatui interface

## License

MIT