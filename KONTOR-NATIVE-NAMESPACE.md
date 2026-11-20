# Native symbols in independently linked executors

Kontor builds each executor and its dependencies independently. Set
`KONTOR_PROTOCOL_BUNDLE=1` and `KONTOR_NATIVE_NAMESPACE` to the executor build's
unique C identifier. The versioned-export macros append that namespace instead
of the package version. This applies to Rust exports, imports, symbol strings,
and the suffix consumed by the existing C helper build scripts.

The namespace is captured when the host procedural macro is compiled. Its build
script tracks both environment variables for Cargo cache invalidation. Missing
namespaces in bundle builds, empty names, and invalid identifiers fail the build.
Without either variable, ordinary builds retain upstream versioned names.

Separate Cargo graphs, Rust compiler metadata, and final native-symbol ownership
audits remain necessary. This patch does not make unified Cargo builds isolate
executors, nor does it authorize sharing runtime globals between them.

This fork change replaces Kontor's version-only Wasmtime releases. Keep it until
the selected upstream provides an equivalent explicit native namespace across
all these symbol producers and consumers, verified by the same linked controls.
