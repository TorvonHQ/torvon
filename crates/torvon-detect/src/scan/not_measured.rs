//! What this version does not examine; the list is not exhaustive. The CBOM and every report
//! carry it.

/// A main limit: the short reports name it.
pub const LIMIT_LANGUAGES: &str =
    "Source code in languages other than Java, C#, TypeScript and JavaScript, including Go and Python";

/// A main limit: the short reports name it.
pub const LIMIT_INDIRECTION: &str =
    "Cryptography reached through wrappers, aliases, reflection, strings built at run time or values the scan cannot resolve";

/// A main limit: the short reports name it.
pub const LIMIT_KEY_FILES: &str = "Committed key, keystore and certificate files";

/// What a scan of this version does not measure, in English.
pub const NOT_MEASURED: &[&str] = &[
    "Cloud and vault settings",
    "Runtime behavior",
    "Compiled binaries",
    "Network traffic",
    "Application-named configuration keys, flat colon-separated keys, and values given as placeholders or environment variables",
    LIMIT_LANGUAGES,
    "Other file kinds, including YAML and properties files, apart from the .NET configuration files and the dependency files that are read",
    "Folders skipped by default (.git, .terraform, node_modules, vendor, target, bin, obj), unless default exclusions are turned off",
    LIMIT_INDIRECTION,
    "Cryptographic APIs and libraries that no built-in rule covers",
    "Post-quantum algorithms in languages other than Java, TypeScript, JavaScript and Terraform",
    LIMIT_KEY_FILES,
    "TLS and cryptography settings in Spring, server and infrastructure configuration (such as nginx, Envoy, Kubernetes and Helm), and the secrets, keys and encoded certificates written in those files",
    "Terraform providers other than hashicorp/aws and hashicorp/tls",
    "Other resources of those two providers, including other AWS resources with a TLS setting, and the origin settings of CloudFront",
    "Terraform values from other files or modules, .tf.json files, what .tfvars files hold other than private keys, and plan and state files (a state file can hold private keys in clear text)",
    "Libraries that are not in the built-in list",
    "Whether the code calls a declared library",
    "Dependency files of Go, Python and other languages",
    "yarn.lock and pnpm-lock.yaml, npm lock files of version 1 and npm lock files over the size limit",
    "Other dependency file names and forms, such as Directory.Build.props, legacy Reference items and other version catalog names",
    "Computed or unusual declarations in Maven, Gradle and .NET project files",
    "Transitive dependencies, except those listed in packages.lock.json, package-lock.json and npm-shrinkwrap.json",
];
