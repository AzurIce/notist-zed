//! Native checks for the manifest and Zed queries, not an extension runtime.

#[cfg(test)]
mod tests {
    use std::{fs, path::PathBuf};
    use tree_sitter::{Language, Parser, Query, QueryCursor, StreamingIterator};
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
            &["Notist", "Notist Markdown"].map(toml::Value::from)
        );
        assert_eq!(server["language_ids"]["Notist"].as_str(), Some("notist"));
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
            ["nmd", "not", "notmd"]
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
        assert_eq!(count, 18);
    }

    #[test]
    fn markdown_queries_limit_attributes_links_and_comments_to_their_source() {
        let source = r#"@!meta.Agent {
  human: true,
}
@Data { id: "intro" }
@Wide@Tag("a")@{ class: "hi" }**bold** 中文@Bob(lead) and contact @Alice
[components](https://github.com/AzurIce/notist-components)：KaTeX、Typst **after**
#sum(12 /* nested /* note */ end */ / 2, // real
  3) // prose"#;
        let language: Language = notist::MARKDOWN_INLINE_LANGUAGE.into();
        let mut parser = Parser::new();
        parser.set_language(&language).unwrap();
        let tree = parser.parse(source, None).unwrap();
        assert!(
            !tree.root_node().has_error(),
            "{}",
            tree.root_node().to_sexp()
        );
        let query = Query::new(
            &language,
            include_str!("../../languages/notist_markdown_inline/highlights.scm"),
        )
        .unwrap();
        let mut cursor = QueryCursor::new();
        let mut captures = cursor.captures(&query, tree.root_node(), source.as_bytes());
        let mut actual = Vec::new();
        while let Some((m, i)) = captures.next() {
            let capture = m.captures[*i];
            let kind = query.capture_names()[capture.index as usize];
            if matches!(
                kind,
                "attribute"
                    | "type"
                    | "property"
                    | "link_uri"
                    | "emphasis.strong"
                    | "comment"
                    | "operator"
            ) {
                actual.push((kind, &source[capture.node.byte_range()]));
            }
        }
        assert_eq!(
            actual,
            [
                ("attribute", "@!"),
                ("type", "meta.Agent"),
                ("property", "human"),
                ("attribute", "@"),
                ("type", "Data"),
                ("property", "id"),
                ("attribute", "@"),
                ("type", "Wide"),
                ("attribute", "@"),
                ("type", "Tag"),
                ("attribute", "@"),
                ("property", "class"),
                ("emphasis.strong", "**bold**"),
                ("link_uri", "https://github.com/AzurIce/notist-components"),
                ("emphasis.strong", "**after**"),
                ("comment", "/* nested /* note */ end */"),
                ("operator", "/"),
                ("comment", "// real"),
            ]
        );
    }

    #[test]
    fn current_syntax_smoke_tests() {
        for (language, source) in [
            (
                notist::LANGUAGE,
                "import \"lib.not\": panel as box, label;\nstruct Wide;\nstruct Tag(String);\nstruct Agent { human: Bool = false, cover: Path = p\"./cover.png\" }\nfn Agent.is_locked(self) -> Bool { self.human }\nfn Document.render(self)[body: Block = blocks(())] -> Block {\n  let title = \"hello\";\n  let a = Agent { human: true };\n  let d = Data { tag: Tag(\"rust\").0, locked: a.is_locked() };\n  [\n    # #(title)\n    #panel()[**Markdown** and #(1_000 + d.len())]\n  ]\n}\nfn labels(xs: List<String>) -> Inline { inlines(for x in xs { text(x) }) }\nfn count() -> Int { make_array().len() }",
            ),
            (
                notist::MARKDOWN_LANGUAGE,
                "@!{ title: \"Guide\", cover: p\"./banner.png\" }\n@!meta.Wide\n@!meta.Agent {\n  human: true,\n  prompt: \"owner\",\n}\n#import \"lib.not\": panel\n\n@Wide\n@Tag(\"rust\")\n@{ id: \"intro\" }\n# Heading\n\n#panel()[\n## Nested\n\n**Markdown** and #(1 + 2)\n]\n",
            ),
            (
                notist::MARKDOWN_INLINE_LANGUAGE,
                "@Wide@Tag(\"a\")@Agent { human: true }@{ class: \"hi\" }**#link(p\"./guide.md\")[guide]** and #(1 + 2) and #for x in (1, 2) [#text(text: str(x))]",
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
