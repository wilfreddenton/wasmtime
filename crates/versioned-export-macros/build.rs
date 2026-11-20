use std::env;

fn main() {
    println!("cargo:rerun-if-env-changed=KONTOR_PROTOCOL_BUNDLE");
    println!("cargo:rerun-if-env-changed=KONTOR_NATIVE_NAMESPACE");
    let namespace = env::var("KONTOR_NATIVE_NAMESPACE");
    let namespace = match namespace {
        Ok(value) => {
            assert!(
                !value.is_empty()
                    && value.bytes().enumerate().all(|(index, byte)| {
                        byte == b'_'
                            || byte.is_ascii_alphabetic()
                            || (index > 0 && byte.is_ascii_digit())
                    }),
                "KONTOR_NATIVE_NAMESPACE must be a nonempty C identifier"
            );
            value
        }
        Err(env::VarError::NotPresent) => {
            assert!(
                env::var_os("KONTOR_PROTOCOL_BUNDLE").is_none(),
                "Kontor protocol bundles require KONTOR_NATIVE_NAMESPACE"
            );
            String::new()
        }
        Err(error) => panic!("invalid KONTOR_NATIVE_NAMESPACE: {error}"),
    };
    // Capture this in the compiled host proc macro, rather than reading the
    // rustc process environment during expansion. Cargo tracks changes above.
    println!("cargo:rustc-env=WASMTIME_NATIVE_NAMESPACE={namespace}");
}
