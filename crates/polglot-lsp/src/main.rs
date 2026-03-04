use std::collections::HashMap;
use std::error::Error;

use lsp_server::{Connection, ExtractError, Message, Notification, Request, RequestId, Response};
use lsp_types::notification::{
    DidChangeTextDocument, DidCloseTextDocument, DidOpenTextDocument, LogMessage,
    Notification as NotificationTrait,
};
use lsp_types::request::{DocumentSymbolRequest, Request as RequestTrait};
use lsp_types::{
    DidChangeTextDocumentParams, DidCloseTextDocumentParams, DidOpenTextDocumentParams,
    DocumentSymbol, DocumentSymbolResponse, InitializeParams, LogMessageParams, MessageType, OneOf,
    Position, Range, ServerCapabilities, SymbolKind, TextDocumentSyncCapability,
    TextDocumentSyncKind, Uri,
};

use polglot_core::AnalysisConfig;

struct ServerState {
    documents: HashMap<Uri, String>,
    config: AnalysisConfig,
}

fn main() -> Result<(), Box<dyn Error + Sync + Send>> {
    env_logger::init();
    eprintln!("polglot-lsp starting");

    let (connection, io_threads) = Connection::stdio();

    let server_capabilities = serde_json::to_value(ServerCapabilities {
        text_document_sync: Some(TextDocumentSyncCapability::Kind(TextDocumentSyncKind::FULL)),
        document_symbol_provider: Some(OneOf::Left(true)),
        ..Default::default()
    })?;

    let init_params = connection.initialize(server_capabilities)?;
    main_loop(connection, init_params)?;
    io_threads.join()?;

    eprintln!("polglot-lsp shut down");
    Ok(())
}

fn main_loop(
    connection: Connection,
    params: serde_json::Value,
) -> Result<(), Box<dyn Error + Sync + Send>> {
    let _init_params: InitializeParams = serde_json::from_value(params)?;

    let mut state = ServerState {
        documents: HashMap::new(),
        config: AnalysisConfig::default(),
    };

    for msg in &connection.receiver {
        match msg {
            Message::Request(req) => {
                if connection.handle_shutdown(&req)? {
                    return Ok(());
                }
                handle_request(&connection, &state, req)?;
            }
            Message::Notification(not) => {
                handle_notification(&connection, &mut state, not)?;
            }
            Message::Response(_) => {}
        }
    }

    Ok(())
}

fn handle_notification(
    connection: &Connection,
    state: &mut ServerState,
    not: Notification,
) -> Result<(), Box<dyn Error + Sync + Send>> {
    match not.method.as_str() {
        <DidOpenTextDocument as NotificationTrait>::METHOD => {
            let params: DidOpenTextDocumentParams = serde_json::from_value(not.params)?;
            let uri = params.text_document.uri.clone();
            let text = params.text_document.text.clone();
            state.documents.insert(uri.clone(), text.clone());
            send_document_info(connection, &uri, &text, &state.config)?;
        }
        <DidChangeTextDocument as NotificationTrait>::METHOD => {
            let params: DidChangeTextDocumentParams = serde_json::from_value(not.params)?;
            let uri = params.text_document.uri.clone();
            if let Some(change) = params.content_changes.into_iter().next() {
                let text = change.text;
                state.documents.insert(uri.clone(), text.clone());
                send_document_info(connection, &uri, &text, &state.config)?;
            }
        }
        <DidCloseTextDocument as NotificationTrait>::METHOD => {
            let params: DidCloseTextDocumentParams = serde_json::from_value(not.params)?;
            state.documents.remove(&params.text_document.uri);
        }
        _ => {}
    }

    Ok(())
}

fn handle_request(
    connection: &Connection,
    state: &ServerState,
    req: Request,
) -> Result<(), Box<dyn Error + Sync + Send>> {
    match req.method.as_str() {
        <DocumentSymbolRequest as RequestTrait>::METHOD => {
            let (id, params) = extract_request::<DocumentSymbolRequest>(req)?;
            let uri = &params.text_document.uri;
            let symbols = if let Some(text) = state.documents.get(uri) {
                build_document_symbols(text)
            } else {
                vec![]
            };

            let result = DocumentSymbolResponse::Nested(symbols);
            let resp = Response::new_ok(id, serde_json::to_value(result)?);
            connection.sender.send(Message::Response(resp))?;
        }
        _ => {
            let resp = Response::new_err(
                req.id,
                lsp_server::ErrorCode::MethodNotFound as i32,
                format!("unknown request: {}", req.method),
            );
            connection.sender.send(Message::Response(resp))?;
        }
    }

    Ok(())
}

fn extract_request<R>(
    req: Request,
) -> Result<(RequestId, R::Params), ExtractError<Request>>
where
    R: lsp_types::request::Request,
    R::Params: serde::de::DeserializeOwned,
{
    req.extract(R::METHOD)
}

fn send_document_info(
    connection: &Connection,
    uri: &Uri,
    text: &str,
    config: &AnalysisConfig,
) -> Result<(), Box<dyn Error + Sync + Send>> {
    let doc = polglot_core::analyze(text, config);

    let lang_str = match doc.language {
        polglot_core::Language::Spanish => "Español",
        polglot_core::Language::English => "English",
        polglot_core::Language::Unknown => "Unknown",
    };

    let message = format!(
        "{} words | {} sections | ~{:.1} min | {}",
        doc.word_count, doc.section_count, doc.reading_time_minutes, lang_str
    );

    // Log to output channel.
    let log_params = LogMessageParams {
        typ: MessageType::INFO,
        message: message.clone(),
    };
    let log_not = lsp_server::Notification::new(
        <LogMessage as NotificationTrait>::METHOD.to_string(),
        log_params,
    );
    connection.sender.send(Message::Notification(log_not))?;

    // Send custom notification for status bar.
    let stats_not = lsp_server::Notification::new(
        "polglot/documentStats".to_string(),
        serde_json::json!({
            "uri": uri.as_str(),
            "wordCount": doc.word_count,
            "sectionCount": doc.section_count,
            "readingTimeMinutes": doc.reading_time_minutes,
            "language": lang_str,
        }),
    );
    connection.sender.send(Message::Notification(stats_not))?;

    Ok(())
}

#[allow(deprecated)] // DocumentSymbol.deprecated field
fn build_document_symbols(text: &str) -> Vec<DocumentSymbol> {
    let sections = polglot_core::parser::extract_sections(text);
    let lines: Vec<&str> = text.lines().collect();

    sections
        .iter()
        .map(|section| {
            let range = Range {
                start: Position {
                    line: section.line_start as u32,
                    character: 0,
                },
                end: Position {
                    line: section.line_end as u32,
                    character: lines
                        .get(section.line_end)
                        .map(|l| l.len() as u32)
                        .unwrap_or(0),
                },
            };
            let selection_range = Range {
                start: Position {
                    line: section.line_start as u32,
                    character: 0,
                },
                end: Position {
                    line: section.line_start as u32,
                    character: lines
                        .get(section.line_start)
                        .map(|l| l.len() as u32)
                        .unwrap_or(0),
                },
            };

            DocumentSymbol {
                name: section.title.clone(),
                detail: Some(format!("h{}", section.level)),
                kind: SymbolKind::STRING,
                tags: None,
                deprecated: None,
                range,
                selection_range,
                children: None,
            }
        })
        .collect()
}
