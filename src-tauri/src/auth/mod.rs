pub mod windows_hello;

pub use windows_hello::{authenticate, is_available, store_key, retrieve_key, remove_key};
