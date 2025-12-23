// src/infrastructure/mod.rs

#[cfg(feature = "memory")]
pub mod memory;

#[cfg(feature = "postgres")]
pub mod postgres;

// #[cfg(feature = "postgres")]
// pub mod postgres;  // When implemented

pub mod repository_impl;  // ← Add this line
pub mod repository_factory;  // ← Add this line

pub use repository_factory::RepositoryFactory;
pub use repository_impl::TaskRepositoryImpl;  // ← Export concrete enum

// Conditional re-exports
#[cfg(feature = "memory")]
pub use memory::InMemoryTaskRepository;

#[cfg(feature = "postgres")]
pub use postgres::PostgresTaskRepository;

// Conditional re-exports
// #[cfg(feature = "memory")]
// use memory::InMemoryTaskRepository;

// Future database implementations
// pub mod postgres;
// pub mod scylladb;