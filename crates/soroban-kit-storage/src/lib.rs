/// Storage Abstraction Helpers
/// 
/// Provides type-safe abstractions for persistent and temporary storage,
/// with automatic TTL management and convenient accessor functions.

pub mod persistent;
pub mod temporary;
pub mod instance;

pub use persistent::Persistent;
pub use temporary::Temporary;
pub use instance::Instance;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_persistent_storage() {
        // TODO: Test persistent storage read/write
    }

    #[test]
    fn test_temporary_storage() {
        // TODO: Test temporary storage with TTL
    }

    #[test]
    fn test_instance_storage() {
        // TODO: Test instance storage operations
    }
}
