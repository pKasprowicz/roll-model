//! The name of this build, made by `build.rs`: `0.10.6` for a build of the release tag, otherwise the
//! version of the last release and the commit (`0.10.6+3ac9c7e`, with `-dirty` after changes git tracks).

pub const VERSION: &str = env!("ROLL_MODEL_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn the_name_of_the_build_starts_with_the_version_of_the_package() {
        assert!(super::VERSION.starts_with(env!("CARGO_PKG_VERSION")), "{}", super::VERSION);
    }
}
