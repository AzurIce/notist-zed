//! Native checks for the manifest and Zed queries, not an extension runtime.

#[cfg(test)]
mod tests {
    use std::{fs, path::PathBuf};
    use tree_sitter::{Language, Parser, Query};
    use tree_sitter_notist as notist;

    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn manifest() -> toml::Value {
        fs::read_to_string(root().join("extension.toml"))
            .unwrap()
            .parse()
            .unwrap()
    }

    fn languages() -> Vec<(&'static str, Language)> {
        vec![
            ("notist", notist::LANGUAGE.into()),
            ("notist_code", notist::CODE_LANGUAGE.into()),
            ("notist_markdown", notist::MARKDOWN_LANGUAGE.into()),
            (
                "notist_markdown_inline",
                notist::MARKDOWN_INLINE_LANGUAGE.into(),
            ),
        ]
    }

    #[test]
    fn manifest_and_file_associations() {
        let manifest = manifest();
        assert_eq!(manifest["schema_version"].as_integer(), Some(1));
        assert_eq!(manifest["id"].as_str(), Some("notist"));
        let server = &manifest["language_servers"]["notist"];
        assert_eq!(
            server["languages"].as_array().unwrap(),
            &["Notist", "Notist Code", "Notist Markdown"].map(toml::Value::from)
        );
        assert_eq!(server["language_ids"]["Notist"].as_str(), Some("notist"));
        assert_eq!(
            server["language_ids"]["Notist Code"].as_str(),
            Some("notist_code")
        );
        assert_eq!(
            server["language_ids"]["Notist Markdown"].as_str(),
            Some("notist_markdown")
        );
        let tests: toml::Value = include_str!("Cargo.toml").parse().unwrap();
        let revision = tests["dev-dependencies"]["tree-sitter-notist"]["rev"]
            .as_str()
            .unwrap();
        let mut suffixes = std::collections::BTreeSet::new();
        for (name, _) in languages() {
            let config: toml::Value =
                fs::read_to_string(root().join(format!("languages/{name}/config.toml")))
                    .unwrap()
                    .parse()
                    .unwrap();
            assert_eq!(config["grammar"].as_str(), Some(name));
            // Zed's BlockCommentConfigHelper requires all four fields in its
            // table representation; parsing as toml::Value alone misses this.
            if let Some(comment) = config.get("block_comment") {
                for field in ["start", "end", "prefix"] {
                    assert!(
                        comment.get(field).and_then(toml::Value::as_str).is_some(),
                        "{name}: block_comment.{field} must be a string"
                    );
                }
                assert!(
                    comment
                        .get("tab_size")
                        .and_then(toml::Value::as_integer)
                        .is_some_and(|size| (1..=128).contains(&size)),
                    "{name}: block_comment.tab_size must be in 1..=128"
                );
            }
            assert_eq!(manifest["grammars"][name]["rev"].as_str(), Some(revision));
            for suffix in config["path_suffixes"].as_array().unwrap() {
                assert!(suffixes.insert(suffix.as_str().unwrap().to_owned()));
            }
        }
        assert_eq!(
            suffixes.into_iter().collect::<Vec<_>>(),
            ["nmd", "not", "notc", "notmd"]
        );
    }

    #[test]
    fn every_query_compiles_against_pinned_grammars() {
        let mut count = 0;
        for (name, language) in languages() {
            let directory = root().join("languages").join(name);
            for entry in fs::read_dir(directory).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().is_some_and(|extension| extension == "scm") {
                    let source = fs::read_to_string(&path).unwrap();
                    let query = Query::new(&language, &source)
                        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
                    if path.file_name().unwrap() == "injections.scm" {
                        for pattern in 0..query.pattern_count() {
                            for property in query.property_settings(pattern) {
                                if property.key.as_ref() == "injection.language" {
                                    assert!(matches!(
                                        property.value.as_deref(),
                                        Some("Notist Markdown" | "Notist Markdown Inline" | "html")
                                    ));
                                }
                            }
                        }
                    }
                    count += 1;
                }
            }
        }
        assert_eq!(count, 22);
    }

    #[test]
    fn current_syntax_smoke_tests() {
        for (language, source) in [
            (
                notist::LANGUAGE,
                "#import \"lib.notc\" as lib;\n= Heading\n#lib.panel(title: \"Hi\")[*body*]",
            ),
            (
                notist::CODE_LANGUAGE,
                "import \"lib.notc\" as lib;\nfn mark<C: Type>[children: C] -> C { if C == InlineContent { [#lib.emph[#children]] } else { [ #children ] } }",
            ),
            (
                notist::MARKDOWN_LANGUAGE,
                "# Heading\n\n#panel()[\n## Nested\n\n**Markdown** and #badge()\n]\n",
            ),
            (
                notist::MARKDOWN_INLINE_LANGUAGE,
                "**#lib.badge<InlineContent>(text: lib.label(1 + 2))[body]**",
            ),
        ] {
            let mut parser = Parser::new();
            parser.set_language(&language.into()).unwrap();
            let tree = parser.parse(source, None).unwrap();
            assert!(
                !tree.root_node().has_error(),
                "{source}: {}",
                tree.root_node().to_sexp()
            );
        }
    }
}
