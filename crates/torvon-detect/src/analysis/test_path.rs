//! Whether a file is test code, decided by its path and name alone.

use torvon_cbom::Context;

/// Directory names whose contents are test code.
const TEST_DIRECTORIES: [&str; 5] = ["test", "tests", "Tests", "testdata", "__tests__"];

/// File name endings that mark a test file.
const TEST_FILE_ENDINGS: [&str; 5] = ["Test.java", "Tests.java", "_test.go", "Test.cs", "Tests.cs"];

/// Extensions of TypeScript and JavaScript files; `.test.<ext>` and `.spec.<ext>` mark a test.
const SCRIPT_EXTENSIONS: [&str; 8] = ["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs"];

/// True for `name.test.ts`, `name.spec.tsx` and the like.
fn is_script_test_name(name: &str) -> bool {
    let Some((stem, extension)) = name.rsplit_once('.') else {
        return false;
    };
    SCRIPT_EXTENSIONS.contains(&extension)
        && stem
            .rsplit_once('.')
            .is_some_and(|(_, kind)| kind == "test" || kind == "spec")
}

/// True for a TypeScript or JavaScript file name.
fn is_script_name(name: &str) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(_, extension)| SCRIPT_EXTENSIONS.contains(&extension))
}

/// True for a .NET test project folder: `App.Tests` or `App.Test`.
fn is_test_project_directory(part: &str) -> bool {
    part.ends_with(".Tests") || part.ends_with(".Test")
}

/// `Context::Test` for a file under `src/test/`, under a directory named `test`, `tests` or
/// `testdata`, or named `*Test.java`, `*Tests.java`, `*_test.go`, `*Test.cs` or `*Tests.cs`,
/// or (C#) under a `Tests` directory or one ending in `.Test` or `.Tests`, or (TypeScript and JavaScript)
/// under `__tests__` or `spec` or named `*.test.<ext>` or `*.spec.<ext>`; `Context::Main` for the
/// rest. The comparison is case-sensitive and file content is never read.
#[must_use]
pub fn context_of(path: &str) -> Context {
    let mut parts: Vec<&str> = path.split('/').collect();
    let name = parts.pop().unwrap_or("");
    let in_test_directory = parts
        .iter()
        .any(|part| TEST_DIRECTORIES.contains(part) || is_test_project_directory(part));
    // Scripts only: `spec` is a common package name in Java.
    let in_spec_directory = is_script_name(name) && parts.contains(&"spec");
    let named_as_test = TEST_FILE_ENDINGS
        .iter()
        .any(|ending| name.ends_with(ending))
        || is_script_test_name(name);
    if in_test_directory || in_spec_directory || named_as_test {
        Context::Test
    } else {
        Context::Main
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_script_extensions_are_those_of_the_script_grammars() {
        use crate::language::SourceLanguage;
        let mut grammars: Vec<&str> = [SourceLanguage::Ts, SourceLanguage::Tsx, SourceLanguage::Js]
            .into_iter()
            .flat_map(|language| language.extensions().iter().copied())
            .collect();
        let mut listed = super::SCRIPT_EXTENSIONS.to_vec();
        grammars.sort_unstable();
        listed.sort_unstable();
        assert_eq!(listed, grammars);
    }

    use super::context_of;
    use torvon_cbom::Context;

    #[test]
    fn csharp_test_projects_and_names_are_test_code() {
        for path in [
            "src/Tests/A.cs",
            "test/A.cs",
            "tests/A.cs",
            "App.Tests/A.cs",
            "App.Test/A.cs",
            "KeysTests.cs",
            "KeysTest.cs",
        ] {
            assert_eq!(context_of(path), Context::Test, "{path}");
        }
        for path in ["Protest.cs", "Latest.cs", "src/Testing/A.cs", "Attests.txt"] {
            assert_eq!(context_of(path), Context::Main, "{path}");
        }
    }

    #[test]
    fn test_directories_and_test_file_names_are_test_code() {
        for path in [
            "src/test/java/A.java",
            "pkg/test/helper.go",
            "tests/Fixture.java",
            "a/testdata/key.go",
            "src/main/FooTest.java",
            "src/main/FooTests.java",
            "pkg/crypto_test.go",
        ] {
            assert_eq!(context_of(path), Context::Test, "{path}");
        }
    }

    #[test]
    fn production_paths_and_names_that_only_contain_test_are_main() {
        for path in [
            "src/main/java/A.java",
            "src/latest/A.java",
            "src/contest/B.java",
            "pkg/testing.go",
            "Attest.java",
            "pkg/test.go",
            "a/Test/B.java",
            "pkg/mytest_go.go",
        ] {
            assert_eq!(context_of(path), Context::Main, "{path}");
        }
    }

    #[test]
    fn script_test_directories_and_names_are_test_code() {
        for path in [
            "src/__tests__/a.ts",
            "src/a.test.ts",
            "src/view.spec.tsx",
            "lib/b.test.mjs",
            "lib/b.spec.cjs",
            "pkg/test/x.js",
            "pkg/testdata/y.ts",
            "a.test.mts",
            "a.spec.jsx",
        ] {
            assert_eq!(context_of(path), Context::Test, "{path}");
        }
    }

    #[test]
    fn script_names_that_only_contain_test_are_main_code() {
        for path in [
            "src/latest.ts",
            "src/attest.js",
            "src/a.test.txt",
            "src/testing.ts",
            "src/Test/a.ts",
            "src/__test__/a.ts",
            "src/a.tests.ts",
            "src/atest.ts",
            "src/a-spec.ts",
        ] {
            assert_eq!(context_of(path), Context::Main, "{path}");
        }
    }

    #[test]
    fn a_spec_directory_holds_test_code_for_scripts_only() {
        for path in ["spec/helper.js", "a/spec/b/c.ts", "spec/x.tsx"] {
            assert_eq!(context_of(path), Context::Test, "{path}");
        }
        // `spec` is a common package name in other languages, and only the exact name counts.
        for path in [
            "spec/A.java",
            "spec/A.cs",
            "spec/main.tf",
            "specs/a.js",
            "Spec/a.js",
            "spec.js",
        ] {
            assert_eq!(context_of(path), Context::Main, "{path}");
        }
    }

    #[test]
    fn a_bare_test_java_follows_the_glob_and_is_test_code() {
        // `*Test.java` lets the star match nothing.
        assert_eq!(context_of("Test.java"), Context::Test);
        assert_eq!(context_of("Tester.java"), Context::Main);
    }
}
