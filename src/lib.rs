use zed_extension_api::{
    self as zed,
    settings::{CommandSettings, LspSettings},
};

fn server_command(
    binary: Option<CommandSettings>,
    mut which: impl FnMut(&str) -> Option<String>,
) -> zed::Result<zed::Command> {
    let path = binary
        .as_ref()
        .and_then(|binary| binary.path.as_deref())
        .unwrap_or("notist");
    if path.trim().is_empty() {
        return Err("lsp.notist.binary.path must not be empty".into());
    }
    let command = which(path)
        .or_else(|| (path.contains('/') || path.contains('\\')).then(|| path.to_owned()))
        .ok_or_else(|| {
            format!(
                "Executable '{path}' not found in the worktree PATH. Install notist or configure lsp.notist.binary in .zed/settings.json"
            )
        })?;
    let mut args = vec!["lsp".into()];
    let mut env = Vec::new();
    if let Some(binary) = binary {
        if let Some(arguments) = binary.arguments {
            args = arguments;
        }
        if let Some(environment) = binary.env {
            env = environment.into_iter().collect();
        }
    }
    Ok(zed::Command { command, args, env })
}

struct NotistExtension;

impl zed::Extension for NotistExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let settings = LspSettings::for_worktree(language_server_id.as_ref(), worktree)?;
        server_command(settings.binary, |path| worktree.which(path))
    }
}

zed::register_extension!(NotistExtension);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_notist_lsp() {
        let command = server_command(None, |name| {
            assert_eq!(name, "notist");
            Some("/bin/notist".into())
        })
        .unwrap();
        assert_eq!(command.command, "/bin/notist");
        assert_eq!(command.args, ["lsp"]);
        assert!(command.env.is_empty());
    }

    #[test]
    fn cargo_override_preserves_arguments_and_environment() {
        let args = vec![
            "run".into(),
            "--quiet".into(),
            "-p".into(),
            "notist-cli".into(),
            "--".into(),
            "lsp".into(),
        ];
        let command = server_command(
            Some(CommandSettings {
                path: Some("cargo".into()),
                arguments: Some(args.clone()),
                env: Some([("RUST_LOG".into(), "debug".into())].into()),
            }),
            |name| (name == "cargo").then(|| "/bin/cargo".into()),
        )
        .unwrap();
        assert_eq!(command.command, "/bin/cargo");
        assert_eq!(command.args, args);
        assert_eq!(command.env, [("RUST_LOG".into(), "debug".into())]);
    }

    #[test]
    fn explicit_empty_arguments_are_not_replaced() {
        let command = server_command(
            Some(CommandSettings {
                path: Some("./target/debug/notist".into()),
                arguments: Some(vec![]),
                env: None,
            }),
            |_| None,
        )
        .unwrap();
        assert_eq!(command.command, "./target/debug/notist");
        assert!(command.args.is_empty());
    }

    #[test]
    fn missing_binary_has_actionable_error() {
        assert!(
            server_command(None, |_| None)
                .unwrap_err()
                .contains("lsp.notist.binary")
        );
    }
}
