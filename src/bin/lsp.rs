//! Language Server for the house_calculator project TOML files.
//!
//! Wire this into your editor (VS Code, Neovim, Helix, etc.) as a
//! language server for TOML files under this project. It provides:
//!
//!   * Diagnostics — same checks as `house_calculator validate`, but
//!     surfaced as red squiggles as you type instead of at run time.
//!   * Completion — context-aware:
//!       - on a key line, suggest field names for the current section
//!       - on a value line, suggest allowed enum variants or catalog tags
//!
//! Talk to the server on stdio using the LSP protocol.

use std::collections::HashMap;
use std::path::PathBuf;

use tokio::sync::RwLock;
use tower_lsp::jsonrpc::Result as LspResult;
use tower_lsp::lsp_types::*;
use tower_lsp::{Client, LanguageServer, LspService, Server};

use house_calculator::commands::validate::validate_configs;
use house_calculator::layers::input::*;
use house_calculator::lsp::context::{completion_context, CompletionContext};
use house_calculator::lsp::diagnose::{diagnose_with_catalog, Catalog, Severity as DiagSeverity};
use house_calculator::lsp::goto::goto_definition_at;
use house_calculator::lsp::hover::hover_at;
use house_calculator::lsp::locate::locate;
use house_calculator::lsp::schema::{FieldKind, Section, TagKind};

struct Backend {
    client: Client,
    /// The workspace root. All config files are resolved relative to this.
    workspace_root: RwLock<Option<PathBuf>>,
    /// Live in-memory text of every open document, keyed by URI. Kept in
    /// sync via `didOpen` / `didChange` so completion can inspect the
    /// buffer's actual state (not just what's on disk).
    docs: RwLock<HashMap<Url, String>>,
}

impl Backend {
    fn new(client: Client) -> Self {
        Self {
            client,
            workspace_root: RwLock::new(None),
            docs: RwLock::new(HashMap::new()),
        }
    }

    async fn root(&self) -> Option<PathBuf> {
        self.workspace_root.read().await.clone()
    }

    /// Load every config from `data/` under the workspace root and run
    /// `validate_configs`. Returns a list of human-readable error strings.
    async fn validate_workspace(&self) -> Vec<String> {
        let root = match self.root().await {
            Some(r) => r,
            None => return vec!["LSP: workspace root not set".into()],
        };

        let read = |p: &str| -> PathBuf { root.join(p) };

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

    /// Build a Catalog by scanning the on-disk catalog files. Skips any
    /// file that fails to load — a broken template file shouldn't kill
    /// the LSP session.
    async fn build_catalog(&self) -> Catalog {
        let mut catalog = Catalog::new();
        let Some(root) = self.root().await else { return catalog };

        if let Ok(c) = load_slabs_config(&root.join(TagKind::SlabTemplate.file())) {
            catalog.insert(TagKind::SlabTemplate, c.slabs.into_iter().map(|s| s.tag).collect());
        }
        if let Ok(c) = load_beams_config(&root.join(TagKind::BeamTemplate.file())) {
            catalog.insert(TagKind::BeamTemplate, c.beams.into_iter().map(|b| b.code).collect());
        }
        if let Ok(c) = load_stairs_config(&root.join(TagKind::StairsTemplate.file())) {
            catalog.insert(TagKind::StairsTemplate, c.stairs.into_iter().map(|s| s.code).collect());
        }
        if let Ok(c) = load_materials_config(&root.join(TagKind::Cement.file())) {
            catalog.insert(TagKind::Cement, c.cement().iter().map(|x| x.tag.clone()).collect());
            catalog.insert(TagKind::Sand,   c.sand().iter().map(|x| x.tag.clone()).collect());
            catalog.insert(TagKind::Steel,  c.steel().iter().map(|x| x.tag.clone()).collect());
        }
        if let Ok(c) = load_mortars_config(&root.join(TagKind::Mortar.file())) {
            catalog.insert(TagKind::Mortar, c.mortars.into_iter().map(|m| m.mix_type).collect());
        }

        catalog
    }

    async fn publish_diagnostics(&self, uri: Url) {
        let buffer_text = self.docs.read().await.get(&uri).cloned();

        // Cross-file validation from disk (typos in template_ref, out-of-bounds
        // floor_index, etc.). If we have the buffer text, place each error on
        // the line that best matches (via `locate`); otherwise the top of the
        // file.
        let cross_file = self.validate_workspace().await;
        let mut diagnostics: Vec<Diagnostic> = cross_file
            .into_iter()
            .map(|msg| {
                let (line, start, end) = match buffer_text.as_deref() {
                    Some(text) => {
                        let loc = locate(text, &msg);
                        (loc.line as u32, loc.col_range.start as u32, loc.col_range.end as u32)
                    }
                    None => (0, 0, 0),
                };
                Diagnostic {
                    range: Range {
                        start: Position { line, character: start },
                        end: Position { line, character: end },
                    },
                    severity: Some(DiagnosticSeverity::ERROR),
                    source: Some("house_calculator".into()),
                    message: msg,
                    ..Default::default()
                }
            })
            .collect();

        // Per-buffer schema checks (unknown keys, invalid enum values,
        // unknown catalog tags) with precise line/col info.
        if let Some(text) = buffer_text {
            let catalog = self.build_catalog().await;
            for d in diagnose_with_catalog(&text, &catalog) {
                diagnostics.push(Diagnostic {
                    range: Range {
                        start: Position { line: d.line as u32, character: d.col_range.start as u32 },
                        end: Position { line: d.line as u32, character: d.col_range.end as u32 },
                    },
                    severity: Some(match d.severity {
                        DiagSeverity::Warning => DiagnosticSeverity::WARNING,
                        DiagSeverity::Error => DiagnosticSeverity::ERROR,
                    }),
                    source: Some("house_calculator".into()),
                    message: d.message,
                    ..Default::default()
                });
            }
        }

        self.client.publish_diagnostics(uri, diagnostics, None).await;
    }

    /// Build completion items for a `TagKind` by reading its catalog file.
    async fn tag_completions(&self, kind: TagKind) -> Vec<CompletionItem> {
        let root = match self.root().await {
            Some(r) => r,
            None => return Vec::new(),
        };
        let path = root.join(kind.file());
        match kind {
            TagKind::SlabTemplate => load_slabs_config(&path)
                .map(|c| c.slabs.into_iter()
                    .map(|s| item(s.tag, format!("slab template — {}", s.name), CompletionItemKind::VALUE))
                    .collect())
                .unwrap_or_default(),
            TagKind::BeamTemplate => load_beams_config(&path)
                .map(|c| c.beams.into_iter()
                    .map(|b| item(b.code, format!("beam template — {}", b.name), CompletionItemKind::VALUE))
                    .collect())
                .unwrap_or_default(),
            TagKind::StairsTemplate => load_stairs_config(&path)
                .map(|c| c.stairs.into_iter()
                    .map(|s| item(s.code, format!("stairs template — {}", s.name), CompletionItemKind::VALUE))
                    .collect())
                .unwrap_or_default(),
            TagKind::Cement => load_materials_config(&path)
                .map(|c| c.cement().iter()
                    .map(|x| item(x.tag.clone(), format!("cement — {}", x.name), CompletionItemKind::VALUE))
                    .collect())
                .unwrap_or_default(),
            TagKind::Sand => load_materials_config(&path)
                .map(|c| c.sand().iter()
                    .map(|x| item(x.tag.clone(), format!("sand — {}", x.name), CompletionItemKind::VALUE))
                    .collect())
                .unwrap_or_default(),
            TagKind::Steel => load_materials_config(&path)
                .map(|c| c.steel().iter()
                    .map(|x| item(x.tag.clone(), format!("steel — {}", x.name), CompletionItemKind::VALUE))
                    .collect())
                .unwrap_or_default(),
            TagKind::Mortar => load_mortars_config(&path)
                .map(|c| c.mortars.into_iter()
                    .map(|m| item(m.mix_type.clone(), format!("mortar — {}", m.name), CompletionItemKind::VALUE))
                    .collect())
                .unwrap_or_default(),
        }
    }

    /// Produce completions for a resolved context.
    async fn build_completions(&self, ctx: CompletionContext) -> Vec<CompletionItem> {
        match ctx {
            CompletionContext::SectionHeader => Section::all()
                .iter()
                .map(|s| item(
                    s.header_path().to_string(),
                    s.description().to_string(),
                    CompletionItemKind::MODULE,
                ))
                .collect(),
            CompletionContext::KeyPosition { section } => section
                .fields()
                .iter()
                .map(|f| {
                    let mut it = item(
                        f.name.to_string(),
                        format!("{}{}", if f.required { "required — " } else { "optional — " }, f.doc),
                        CompletionItemKind::FIELD,
                    );
                    // Snippet: type "name = " so the user goes straight to the value.
                    it.insert_text = Some(format!("{} = ", f.name));
                    it
                })
                .collect(),
            CompletionContext::ValuePosition { section, field } => {
                let Some(spec) = section.fields().iter().find(|f| f.name == field) else {
                    return Vec::new();
                };
                match spec.kind {
                    FieldKind::Enum(f) => f()
                        .iter()
                        .map(|v| item(v.to_string(), spec.doc.into(), CompletionItemKind::ENUM_MEMBER))
                        .collect(),
                    FieldKind::TagRef(kind) => self.tag_completions(kind).await,
                    _ => Vec::new(),
                }
            }
            CompletionContext::Unknown => Vec::new(),
        }
    }
}

fn item(label: String, detail: String, kind: CompletionItemKind) -> CompletionItem {
    CompletionItem {
        label,
        detail: Some(detail),
        kind: Some(kind),
        ..Default::default()
    }
}

#[tower_lsp::async_trait]
impl LanguageServer for Backend {
    async fn initialize(&self, params: InitializeParams) -> LspResult<InitializeResult> {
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
                    trigger_characters: Some(vec![
                        "\"".into(), "=".into(), " ".into(), "[".into(), ".".into(),
                    ]),
                    ..Default::default()
                }),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                definition_provider: Some(OneOf::Left(true)),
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
        self.docs.write().await.insert(
            params.text_document.uri.clone(),
            params.text_document.text.clone(),
        );
        self.publish_diagnostics(params.text_document.uri).await;
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        // TextDocumentSyncKind::FULL guarantees a single full-text change.
        if let Some(change) = params.content_changes.into_iter().next() {
            self.docs.write().await.insert(params.text_document.uri.clone(), change.text);
        }
        self.publish_diagnostics(params.text_document.uri).await;
    }

    async fn did_save(&self, params: DidSaveTextDocumentParams) {
        self.publish_diagnostics(params.text_document.uri).await;
    }

    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        self.docs.write().await.remove(&params.text_document.uri);
    }

    async fn completion(&self, params: CompletionParams) -> LspResult<Option<CompletionResponse>> {
        let uri = params.text_document_position.text_document.uri;
        let pos = params.text_document_position.position;
        let text = self.docs.read().await.get(&uri).cloned().unwrap_or_default();
        let ctx = completion_context(&text, pos.line as usize, pos.character as usize);
        let items = self.build_completions(ctx).await;
        Ok(Some(CompletionResponse::Array(items)))
    }

    async fn hover(&self, params: HoverParams) -> LspResult<Option<Hover>> {
        let uri = params.text_document_position_params.text_document.uri;
        let pos = params.text_document_position_params.position;
        let text = self.docs.read().await.get(&uri).cloned().unwrap_or_default();
        let Some(info) = hover_at(&text, pos.line as usize, pos.character as usize) else {
            return Ok(None);
        };
        Ok(Some(Hover {
            contents: HoverContents::Markup(MarkupContent {
                kind: MarkupKind::Markdown,
                value: info.markdown,
            }),
            range: Some(Range {
                start: Position { line: info.line as u32, character: info.col_range.start as u32 },
                end: Position { line: info.line as u32, character: info.col_range.end as u32 },
            }),
        }))
    }

    async fn goto_definition(
        &self,
        params: GotoDefinitionParams,
    ) -> LspResult<Option<GotoDefinitionResponse>> {
        let uri = params.text_document_position_params.text_document.uri;
        let pos = params.text_document_position_params.position;
        let text = self.docs.read().await.get(&uri).cloned().unwrap_or_default();
        let Some(root) = self.root().await else { return Ok(None) };

        let target = goto_definition_at(
            &text,
            pos.line as usize,
            pos.character as usize,
            &root,
            |path| std::fs::read_to_string(path).ok(),
        );

        let Some(target) = target else { return Ok(None) };
        let Ok(target_uri) = Url::from_file_path(&target.path) else {
            return Ok(None);
        };

        Ok(Some(GotoDefinitionResponse::Scalar(Location {
            uri: target_uri,
            range: Range {
                start: Position { line: target.line as u32, character: target.col_range.start as u32 },
                end: Position { line: target.line as u32, character: target.col_range.end as u32 },
            },
        })))
    }
}

#[tokio::main]
async fn main() {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    let (service, socket) = LspService::new(Backend::new);
    Server::new(stdin, stdout, socket).serve(service).await;
}
