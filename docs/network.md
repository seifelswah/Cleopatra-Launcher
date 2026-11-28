# Network access

Phase 1 performs no outbound requests. Rust dependency resolution/build may contact `crates.io` and its configured registry/mirror; these are build-time requests made by Cargo. Future runtime hosts must be listed here before implementation.
