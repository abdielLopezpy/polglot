use zed_extension_api as zed;

struct PolglotExtension;

impl zed::Extension for PolglotExtension {
    fn new() -> Self {
        PolglotExtension
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let path = worktree
            .which("polglot-lsp")
            .ok_or_else(|| "polglot-lsp not found in PATH. Install it first.".to_string())?;

        Ok(zed::Command {
            command: path,
            args: vec![],
            env: Default::default(),
        })
    }
}

zed::register_extension!(PolglotExtension);
