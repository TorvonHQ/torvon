//! What this version does not examine; the list is not exhaustive. The CBOM and every report
//! carry it.

/// What a scan of this version does not measure, in English.
pub const NOT_MEASURED: &[&str] = &[
    "Cloud and vault settings",
    "Runtime behavior",
    "Compiled binaries",
    "Network traffic",
    "Application-named configuration keys, flat colon-separated keys, and values given as placeholders or environment variables",
    "Source code in languages other than Java, C#, TypeScript and JavaScript, including Go and Python",
    "Other file kinds, including YAML and properties files, apart from the .NET configuration and dependency files that are read",
    "Folders skipped by default (.git, node_modules, vendor, target, bin, obj), unless default exclusions are turned off",
    "Cryptography reached through wrappers, aliases, reflection, strings built at run time or values the scan cannot resolve",
    "Cryptographic APIs and libraries that no built-in rule covers",
    "Post-quantum algorithms in languages other than Java",
    "Committed key, keystore and certificate files",
    "TLS and cryptography settings in Spring, server and infrastructure configuration (such as nginx, Envoy, Kubernetes and Terraform), and the secrets, keys and encoded certificates written in those files",
    "Libraries that are not in the built-in list",
    "Whether the code calls a declared library",
    "Dependency files of Go, Python and other languages",
    "package.json and the TypeScript and JavaScript lock files",
    "Other dependency file names and forms, such as Directory.Build.props, legacy Reference items and other version catalog names",
    "Computed or unusual declarations in Maven, Gradle and .NET project files",
    "Transitive dependencies, except those listed in packages.lock.json",
];
