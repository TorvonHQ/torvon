//! Tests of the language classification.

use super::{PathKind, SourceLanguage};
use torvon_rules::{ConfigGrammar, Language, Rule};

#[test]
fn the_extension_decides_and_is_case_sensitive() {
    assert_eq!(
        SourceLanguage::from_path("src/A.java"),
        Some(SourceLanguage::Java)
    );
    assert_eq!(
        SourceLanguage::from_path("cmd/main.go"),
        Some(SourceLanguage::Go)
    );
    for path in [
        "A.JAVA",
        "A.javax",
        "README.md",
        "Makefile",
        "go",
        ".java.txt",
        "A.TS",
        "a.tsx.txt",
        "ts",
        ".ts.bak",
        "a.js.map",
        "a.json",
    ] {
        assert_eq!(SourceLanguage::from_path(path), None, "{path}");
    }
}

#[test]
fn typescript_and_javascript_extensions_pick_their_grammar() {
    for (path, expected) in [
        ("a.ts", SourceLanguage::Ts),
        ("web/a.mts", SourceLanguage::Ts),
        ("a.cts", SourceLanguage::Ts),
        ("web/view.tsx", SourceLanguage::Tsx),
        ("a.js", SourceLanguage::Js),
        ("a.mjs", SourceLanguage::Js),
        ("a.cjs", SourceLanguage::Js),
        ("web/view.jsx", SourceLanguage::Js),
    ] {
        assert_eq!(SourceLanguage::from_path(path), Some(expected), "{path}");
    }
}

#[test]
fn only_a_lowercase_cs_extension_is_csharp() {
    for path in ["Program.cs", "src/App/Keys.cs"] {
        assert_eq!(
            SourceLanguage::from_path(path),
            Some(SourceLanguage::Csharp),
            "{path}"
        );
    }
    for path in [
        "A.CS", "a.cs.txt", "cs", ".cs.bak", "a.cshtml", "a.csx", "a.vb", "a.csproj",
    ] {
        assert_eq!(SourceLanguage::from_path(path), None, "{path}");
    }
    assert_eq!(SourceLanguage::Csharp.name(), "csharp");
    assert_eq!(SourceLanguage::Csharp.extensions(), ["cs"]);
    assert!(SourceLanguage::all_extensions().contains(&"cs"));
}

#[test]
fn a_declaration_file_is_neither_source_nor_other() {
    for path in ["types.d.ts", "src/types.d.mts", "x/y.d.cts"] {
        assert_eq!(SourceLanguage::classify(path), PathKind::Declaration);
        assert_eq!(SourceLanguage::from_path(path), None, "{path}");
        assert_eq!(
            SourceLanguage::grammar_of_name(path),
            Some(SourceLanguage::Ts),
            "{path}"
        );
    }
    assert_eq!(
        SourceLanguage::classify("a.d.tsx"),
        PathKind::Source(SourceLanguage::Tsx)
    );
    assert_eq!(
        SourceLanguage::classify("d.ts"),
        PathKind::Source(SourceLanguage::Ts)
    );
}

#[test]
fn a_dot_file_named_java_is_still_by_extension() {
    assert_eq!(
        SourceLanguage::from_path("dir/.java"),
        Some(SourceLanguage::Java)
    );
}

#[test]
fn languages_map_to_and_from_the_rule_languages() {
    for language in SourceLanguage::ALL {
        assert!(SourceLanguage::grammars_of(language.rules_language()).contains(&language));
    }
    assert!(SourceLanguage::grammars_of(Language::Python).is_empty());
    assert_eq!(
        SourceLanguage::grammars_of(Language::Csharp),
        [
            SourceLanguage::Csharp,
            SourceLanguage::Json,
            SourceLanguage::Xml
        ]
    );
    assert_eq!(
        SourceLanguage::grammars_of(Language::Ts),
        [SourceLanguage::Ts, SourceLanguage::Tsx]
    );
    assert_eq!(
        SourceLanguage::grammars_of(Language::Js),
        [SourceLanguage::Js]
    );
    assert_eq!(SourceLanguage::Java.name(), "java");
    assert_eq!(SourceLanguage::Tsx.name(), "ts");
    assert_eq!(SourceLanguage::Js.name(), "js");
}

#[test]
fn the_grammar_extensions_match_the_rule_language_extensions() {
    for language in [
        Language::Java,
        Language::Go,
        Language::Ts,
        Language::Js,
        Language::Csharp,
    ] {
        let mut from_grammars: Vec<&str> = SourceLanguage::grammars_of(language)
            .iter()
            .flat_map(|grammar| grammar.extensions().iter().copied())
            .collect();
        let mut from_rules: Vec<&str> = language.extensions().to_vec();
        from_grammars.sort_unstable();
        from_rules.sort_unstable();
        assert_eq!(from_grammars, from_rules, "{}", language.as_str());
    }
}

#[test]
fn configuration_names_are_json_and_xml_sources_whatever_the_folder() {
    for (path, expected) in [
        ("appsettings.json", SourceLanguage::Json),
        ("src/Api/appsettings.Production.json", SourceLanguage::Json),
        ("web.config", SourceLanguage::Xml),
        ("site/web.Release.config", SourceLanguage::Xml),
        ("app.config", SourceLanguage::Xml),
        ("Site/Web.config", SourceLanguage::Xml),
        ("App.config", SourceLanguage::Xml),
    ] {
        assert_eq!(SourceLanguage::from_path(path), Some(expected), "{path}");
        assert_eq!(SourceLanguage::grammar_of_name(path), Some(expected));
        assert_eq!(expected.rules_language(), Language::Csharp);
    }
}

#[test]
fn other_json_and_config_files_are_not_source() {
    for path in [
        "package.json",
        "tsconfig.json",
        "nuget.config",
        "webapp.config",
        "appsettings.json.bak",
        "src/appsettings/data.json",
        "appsettings.Production.json/readme.txt",
    ] {
        assert_eq!(SourceLanguage::classify(path), PathKind::Other, "{path}");
        assert_eq!(SourceLanguage::grammar_of_name(path), None, "{path}");
    }
}

#[test]
fn the_configuration_languages_have_no_extension_and_nine_values_exist() {
    assert_eq!(SourceLanguage::ALL.len(), 9);
    assert!(SourceLanguage::Json.extensions().is_empty());
    assert!(SourceLanguage::Xml.extensions().is_empty());
    assert!(!SourceLanguage::all_extensions().contains(&"json"));
    assert!(!SourceLanguage::all_extensions().contains(&"config"));
    assert_eq!(
        SourceLanguage::Json.config_grammar(),
        Some(ConfigGrammar::Json)
    );
    assert_eq!(SourceLanguage::Csharp.config_grammar(), None);
}

#[test]
fn a_rule_goes_to_the_engine_of_its_language_and_grammar_only() {
    use torvon_rules::{ContextWords, Pattern, Severity};
    let pattern = Pattern::Query {
        expression: "(pair) @finding".to_string(),
        context: ContextWords::default(),
    };
    let code = Rule::new(
        "a-csharp",
        Language::Csharp,
        pattern.clone(),
        Severity::High,
        "r",
    );
    let json = Rule {
        grammar: Some(ConfigGrammar::Json),
        ..code.clone()
    };
    let xml = Rule {
        grammar: Some(ConfigGrammar::Xml),
        ..code.clone()
    };
    for (rule, only) in [
        (&code, SourceLanguage::Csharp),
        (&json, SourceLanguage::Json),
        (&xml, SourceLanguage::Xml),
    ] {
        let taken: Vec<_> = SourceLanguage::ALL
            .into_iter()
            .filter(|language| language.takes(rule))
            .collect();
        assert_eq!(taken, [only]);
    }
}

#[test]
fn only_lowercase_tf_tofu_and_tfvars_extensions_are_terraform() {
    for path in ["main.tf", "infra/kms.tofu", "prod.tfvars"] {
        assert_eq!(
            SourceLanguage::from_path(path),
            Some(SourceLanguage::Terraform),
            "{path}"
        );
    }
    for path in [
        "A.TF",
        "a.tf.json",
        "a.tfvars.json",
        "a.tfstate",
        "a.hcl",
        "tf",
    ] {
        assert_eq!(SourceLanguage::from_path(path), None, "{path}");
    }
    assert_eq!(SourceLanguage::Terraform.name(), "terraform");
    assert_eq!(
        SourceLanguage::Terraform.extensions(),
        ["tf", "tofu", "tfvars"]
    );
    assert_eq!(
        SourceLanguage::grammars_of(Language::Terraform),
        [SourceLanguage::Terraform]
    );
}
