# openidea-flatbuffers-plugin

[OpenIDEA](https://github.com/l0ng-ai/openidea) plugin for [FlatBuffers](https://flatbuffers.dev) schema files (`.fbs`).

This is a community project, not affiliated with Google or the OpenIDEA team.

## Features

- Syntax highlighting
- Structure view and code folding
- File icon
- Optional language server: [flatbuffers-language-server](https://github.com/smpanaro/flatbuffers-language-server)

## Capabilities

| Capability | Why |
|---|---|
| `process:flatbuffers-language-server` (optional) | Starts the language server for completion and navigation. Everything else works without it. |

To use it, install `flatbuffers-language-server`, make sure it is in your `PATH` and grant the capability.

## Build

```sh
rustup target add wasm32-wasip2
cargo test
openidea-plugin build
```

To try it in the IDE: `openidea-plugin link`, then reload in Settings > Plugins.

## License

Apache-2.0
