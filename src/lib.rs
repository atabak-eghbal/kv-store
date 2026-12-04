//! Crash-safe embedded key-value store. Starter skeleton only: nothing is implemented yet.

/// Crate version, as declared in Cargo.toml.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn crate_builds() {
        assert!(!super::version().is_empty());
    }
}
