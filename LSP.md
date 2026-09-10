# Language Server

`house_calculator_lsp` is a Language Server for this project's TOML config
files. Point your editor at it and you get:

- **Diagnostics**: same checks as `house_calculator validate`, but shown as
  red squiggles as you edit. Fires on file open, change, and save.
- **Completion**: on any `.toml` file in the project, ask for completions
  and you get the list of known slab / beam / stairs template tags, each
  labeled with its template name.

## Build

```
cargo build --release --bin house_calculator_lsp
```

The binary is at `target/release/house_calculator_lsp`.

## Editor setup

### Neovim (nvim-lspconfig)

```lua
local configs = require('lspconfig.configs')
local util = require('lspconfig.util')

if not configs.house_calculator then
    configs.house_calculator = {
        default_config = {
            cmd = { '/absolute/path/to/target/release/house_calculator_lsp' },
            filetypes = { 'toml' },
            root_dir = util.root_pattern('Cargo.toml', 'data'),
        },
    }
end

require('lspconfig').house_calculator.setup {}
```

### VS Code

Use an "LSP for any language" extension (e.g., "Generic LSP Client") and
point its `command` setting at the binary above. Filter by workspace to
avoid running on unrelated TOML.

### Helix

In `.helix/languages.toml` under your project:

```toml
[[language]]
name = "toml"
language-servers = ["house_calculator"]

[language-server.house_calculator]
command = "/absolute/path/to/target/release/house_calculator_lsp"
```

## Known limitations (V1)

- **Reads from disk, not the buffer.** Diagnostics reflect what's on disk,
  so unsaved edits aren't linted yet. Save the file to see updated
  errors. (Fix: parse the in-memory text supplied by `didChange`.)
- **All errors point at line 1.** No source-span information yet; every
  diagnostic is attached to the top of the file. (Fix: use
  `serde_spanned` to carry line numbers through parsing.)
- **Completion is context-blind.** Suggests all template tags regardless
  of whether you're on a slab, beam, or stairs element — pick the one
  whose name fits. (Fix: inspect the surrounding TOML table.)

None of these are blocking — the current LSP catches every error the
`validate` command catches, plus autocompletes long template names.

## What it doesn't do

- No hover, no go-to-definition, no code actions.
- No support for other project files beyond the ones under `data/`.
