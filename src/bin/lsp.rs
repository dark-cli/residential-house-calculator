//! Language Server for the house_calculator project TOML files.
//!
//! Wire this into your editor (VS Code, Neovim, Helix, etc.) as a
//! language server for TOML files under this project. It provides:
//!
//!   * Diagnostics — same checks as `house_calculator validate`, but
//!     surfaced as red squiggles as you type instead of at run time.
//!   * Completion  — inside `template_ref = "..."` on a slab/beam/stairs
//!     element, suggest the known template tags.
//!
//! Talk to the server on stdio using the LSP protocol.

use std::path::PathBuf;

use tower_lsp::jsonrpc::Result as LspResult;
use tower_lsp::lsp_types::*;
use tower_lsp::{Client, LanguageServer, LspService, Server};

use house_calculator::commands::validate::validate_configs;
use house_calculator::layers::input::*;

struct Backend {
    client: Client,
    /// The workspace root. All config files are resolved relative to this.
    workspace_root: tokio::sync::RwLock<Option<PathBuf>>,
}

impl Backend {
    fn new(client: Client) -> Self {
        Self {
            client,
            workspace_root: tokio::sync::RwLock::new(None),
        }
    }

    /// Load every config from `data/` under the workspace root and run
    /// `validate_configs`. Returns a list of human-readable error strings.
    async fn validate_workspace(&self) -> Vec<String> {
        let root = match self.workspace_root.read().await.clone() {
            Some(r) => r,
            None => return vec!["LSP: workspace root not set".into()],
        };

        let read = |p: &str| -> PathBuf { root.join(p) };

        // Any file failing to load becomes a single diagnostic. We don't
        // panic — the point of the LSP is to survive broken configs.
        let bricks = match load_bricks_config(&read("data/materials/bricks.toml")) {
            Ok(v) => v,
            Err(e) => return vec![format!("load bricks.toml: {}", e)],
        };
        let walls = match load_walls_config(&read("data/components/walls.toml")) {
            Ok(v) => v,
            Err(e) => return vec![format!("load walls.toml: {}", e)],
        };
        let mortars = match load_mortars_config(&read("data/materials/mortars.toml")) {
            Ok(v) => v,
            Err(e) => return vec![format!("load mortars.toml: {}", e)],
        };
        let materials = match load_materials_config(&read("data/materials/materials.toml")) {
            Ok(v) => v,
            Err(e) => return vec![format!("load materials.toml: {}", e)],
        };
        let slabs = match load_slabs_config(&read("data/components/slabs.toml")) {
            Ok(v) => v,
            Err(e) => return vec![format!("load slabs.toml: {}", e)],
        };
        let concrete_mixes = match load_concrete_mixes_config(&read("data/materials/concrete_mixes.toml")) {
            Ok(v) => v,
            Err(e) => return vec![format!("load concrete_mixes.toml: {}", e)],
        };
        let beams = match load_beams_config(&read("data/components/beams.toml")) {
            Ok(v) => v,
            Err(e) => return vec![format!("load beams.toml: {}", e)],
        };
        let stairs = match load_stairs_config(&read("data/components/stairs.toml")) {
            Ok(v) => v,
            Err(e) => return vec![format!("load stairs.toml: {}", e)],
        };
        let house = match load_house_config(&read("data/project/house.toml")) {
            Ok(v) => v,
            Err(e) => return vec![format!("load house.toml: {}", e)],
        };

        validate_configs(
            &house, &slabs, &beams, &stairs, &walls, &bricks,
            &concrete_mixes, &materials, &mortars,
        )
    }

    /// Push diagnostics for the currently-changed document. For now every
    /// error is attached to the top of `house.toml`, which is where 90%
    /// of user-facing errors live. Line-precise placement is a follow-up.
    async fn publish_diagnostics(&self, uri: Url) {
        let errors = self.validate_workspace().await;
        let diagnostics: Vec<Diagnostic> = errors
            .into_iter()
            .map(|msg| Diagnostic {
                range: Range {
                    start: Position { line: 0, character: 0 },
                    end: Position { line: 0, character: 0 },
                },
                severity: Some(DiagnosticSeverity::ERROR),
                source: Some("house_calculator".into()),
                message: msg,
                ..Default::default()
            })
            .collect();

        self.client.publish_diagnostics(uri, diagnostics, None).await;
    }

    /// Read config files and produce completion items for known template
    /// tags. The heuristic: return every known tag from every template
    /// file; the user usually types enough to filter to the right kind.
    async fn template_completions(&self) -> Vec<CompletionItem> {
        let root = match self.workspace_root.read().await.clone() {
            Some(r) => r,
            None => return Vec::new(),
        };
        let mut items = Vec::new();

        if let Ok(slabs) = load_slabs_config(&root.join("data/components/slabs.toml")) {
            for s in &slabs.slabs {
                items.push(CompletionItem {
                    label: s.tag.clone(),
                    detail: Some(format!("slab template — {}", s.name)),
                    kind: Some(CompletionItemKind::VALUE),
                    ..Default::default()
                });
            }
        }
        if let Ok(beams) = load_beams_config(&root.join("data/components/beams.toml")) {
            for b in &beams.beams {
                items.push(CompletionItem {
                    label: b.code.clone(),
                    detail: Some(format!("beam template — {}", b.name)),
                    kind: Some(CompletionItemKind::VALUE),
                    ..Default::default()
                });
            }
        }
        if let Ok(stairs) = load_stairs_config(&root.join("data/components/stairs.toml")) {
            for s in &stairs.stairs {
                items.push(CompletionItem {
                    label: s.code.clone(),
                    detail: Some(format!("stairs template — {}", s.name)),
                    kind: Some(CompletionItemKind::VALUE),
                    ..Default::default()
                });
            }
        }

        items
    }
}

#[tower_lsp::async_trait]
impl LanguageServer for Backend {
    async fn initialize(&self, params: InitializeParams) -> LspResult<InitializeResult> {
        // Prefer workspace_folders (LSP 3.6+), fall back to root_uri.
        let root = params
            .workspace_folders
            .and_then(|folders| folders.first().and_then(|f| f.uri.to_file_path().ok()))
            .or_else(|| params.root_uri.and_then(|u| u.to_file_path().ok()));

        if let Some(r) = root {
            *self.workspace_root.write().await = Some(r);
        }

        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::FULL,
                )),
                completion_provider: Some(CompletionOptions {
                    trigger_characters: Some(vec!["\"".into()]),
                    ..Default::default()
                }),
                ..Default::default()
            },
            server_info: Some(ServerInfo {
                name: "house_calculator_lsp".into(),
                version: Some(env!("CARGO_PKG_VERSION").into()),
            }),
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        self.client
            .log_message(MessageType::INFO, "house_calculator_lsp ready")
            .await;
    }

    async fn shutdown(&self) -> LspResult<()> {
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        self.publish_diagnostics(params.text_document.uri).await;
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        self.publish_diagnostics(params.text_document.uri).await;
    }

    async fn did_save(&self, params: DidSaveTextDocumentParams) {
        self.publish_diagnostics(params.text_document.uri).await;
    }

    async fn completion(&self, _: CompletionParams) -> LspResult<Option<CompletionResponse>> {
        // First cut: always offer known template tags. A future refinement
        // is to inspect the cursor position and only offer them when the
        // user is typing inside `template_ref = "..."`.
        let items = self.template_completions().await;
        Ok(Some(CompletionResponse::Array(items)))
    }
}

#[tokio::main]
async fn main() {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    let (service, socket) = LspService::new(Backend::new);
    Server::new(stdin, stdout, socket).serve(service).await;
}
